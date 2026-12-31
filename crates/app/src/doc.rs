// the document of one part: steps, each a sketch on a plane pulled into or out of the body.
// the first step makes the body, later steps add material on a flat face or cut into it.
// everything changes only through text commands (run), so the mouse, a script and later an
// AI use one and the same door:
//   rect x0 y0 x1 y1 | poly x y x y x y ... | circle cx cy r
//   ngon cx cy sides flats degrees   (a regular polygon by the distance between flat sides)
//   aux px py dx dy   (a helper line without end through a point; not part of the body)
//   len <line> <mm> | dia <circle> <mm>
//   extrude <mm> [new|add|cut] | clear | undo
//   sketch add|cut ox oy oz ux uy uz vx vy vz nx ny nz   (a new sketch on that plane)
// the sketch commands go to the last step. a command that fails changes nothing
use crate::model::{self, Frame, How, Outline, Part, Shape, Sheet};
use crate::regions::Piece;
use cadaster_sketch::{Rule, Sketch, Status};
#[path = "doc_regions.rs"]
mod doc_regions;
#[path = "doc_overlap.rs"]
mod doc_overlap;
// what made a face of the body
#[path = "doc_face.rs"]
mod doc_face;
pub(crate) use doc_face::Replays;
pub(crate) use doc_join::JOINED;
#[path = "doc_fillet.rs"]
mod doc_fillet;
#[path = "doc_delete.rs"]
mod doc_delete;
#[path = "doc_pieces.rs"]
mod doc_pieces;
#[path = "doc_join.rs"]
mod doc_join;
#[path = "doc_lean.rs"]
mod doc_lean;
#[path = "doc_curves.rs"]
mod doc_curves;
#[path = "doc_helpers.rs"]
mod doc_helpers;
pub(crate) use doc_helpers::{degrees_of, off_from, side_of, turned, HelperLine};
#[path = "doc_mirror.rs"]
mod doc_mirror;
#[path = "doc_corner.rs"]
mod doc_corner;
#[path = "doc_image.rs"]
mod doc_image;
#[cfg(test)]
pub(crate) use doc_image::enclosed;
#[path = "stand.rs"]
mod stand;
pub(crate) use stand::{Stand, STANDS};
#[path = "doc_move.rs"] mod doc_move;
#[path = "doc_touching.rs"] mod doc_touching;
pub(crate) use {doc_move::Pieces, doc_touching::{Aim, LineEnd, Meant, Wish}};
pub(crate) use doc_regions::{read_takes, sketch_commands as region_sketch, takes_in, Name, Pick, WallPiece, TAKES};
pub(crate) use doc_lean::{curved, first_body, lean_words, piece as lean_piece, read_leans, widens, SideLean, SideOn, LEANS};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Op {
    New,
    Add,
    Cut,
}

impl Op {
    pub fn word(self) -> &'static str {
        match self {
            Op::New => "new",
            Op::Add => "add",
            Op::Cut => "cut",
        }
    }

    fn read(s: &str) -> Option<Op> {
        [Op::New, Op::Add, Op::Cut].into_iter().find(|o| o.word() == s)
    }
}

/// what the last sketch is made into
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Make {
    pub h: f64,
    pub op: Op,
    pub how: How,
    /// Pull: draft angle of the walls; Chamfer: angle between the cone and the face
    pub angle: f64,
    /// Pull: [twist in degrees, 0]; Turn: [pitch, turns]
    pub screw: [f64; 2],
    /// Sheet: thickness, bend radius, K and side
    pub sheet: Option<Sheet>,
    /// Pull: h counts along the normal of the sketch, wherever that lies
    pub anywhere: bool,
    /// Pull: it begins off its sketch, or goes to both sides
    pub stand: Stand,
    /// Pull that cuts: right through the part, whatever it becomes
    pub through: bool,
}

/// the word of `extrude` for that
pub(crate) const ANYWHERE: &str = "anywhere";
/// the word of `extrude .. cut` for one that goes right through the part, whatever it becomes (pulling.rs right_through)
pub(crate) const THROUGH: &str = "through";

/// the largest turn between two drawn points of an arc of a sketch (radians)
#[allow(dead_code)] const ARC_STEP: f64 = cadaster_kernel::numbers::DEFAULT.angle.mesh_step.model_arc_step;

#[derive(Clone)]
enum Closed {
    Path(Vec<usize>),
    Circle(usize),
    /// a chain of lines that is not closed: the profile of a bent sheet
    Open(Vec<usize>),
}

/// which flat face of an earlier sketch a sketch lies on
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    /// where the pull of that sketch ends: the top of what it added, the floor of what it
    /// cut, the far side of the first body
    End,
    /// the plane that sketch was drawn on, seen from the other side: the bottom of the
    /// first body
    Start,
}

impl Role {
    pub fn word(self, op: Op) -> &'static str {
        match (self, op) {
            (Role::Start, _) => "bottom",
            (Role::End, Op::Cut) => "floor",
            (Role::End, _) => "top",
        }
    }
}

/// a thread tag as the picture and the notes need it, in the coordinates of the part
#[derive(Clone, Copy, Debug)]
pub struct ThreadTag {
    /// the sketch (from 1) and the circle of it that carry the tag
    pub sketch: usize,
    pub circle: usize,
    /// where the thread starts on the axis, and the direction it runs (length 1)
    pub start: [f64; 3],
    pub axis: [f64; 3],
    /// the radius of the cylinder or hole that carries it
    pub radius: f64,
    pub diameter: f64,
    pub pitch: f64,
    pub length: f64,
    /// in a hole
    pub inside: bool,
}

/// one sketch on its plane and what is made of it
#[derive(Clone)]
struct Step {
    /// the plane of the sketch in the coordinates of the part. For a sketch that lies on a
    /// face of an earlier sketch (see on) this is only the place it had when it was made.
    frame: Frame,
    /// the sketch lies on this face of this earlier sketch (number from 0) and follows it
    /// when that sketch changes
    on: Option<(usize, Role)>,
    /// thread tags: circle of this sketch, nominal diameter, pitch, length (None: all of it).
    /// A tag is a note on the cylinder or hole; the body itself stays smooth.
    threads: Vec<(usize, f64, f64, Option<f64>)>,
    plane: String,
    op: Op,
    /// None: not pulled yet
    height: Option<f64>,
    how: How,
    angle: f64,
    /// Pull: the lines and circles that lean by their own angle, not by `angle` (doc_lean.rs); and what they were before an
    /// open panel tried others
    leans: Vec<SideLean>,
    leans_was: Option<Vec<SideLean>>,
    leans_tried: Option<Vec<SideLean>>,
    /// Pull: [twist in degrees over the height, 0]; Turn: [pitch, turns] of a screw sweep
    screw: [f64; 2],
    sheet: Option<Sheet>,
    sk: Sketch,
    lines: Vec<[usize; 2]>,
    /// per line (same numbers): 0 straight; else it is an arc: the tangent of a quarter of its
    /// sweep, above 0 counter-clockwise (Piece::bulged). Kept so, an arc always runs through
    /// its two points and keeps its angle when they move
    bulge: Vec<f64>,
    /// center point and radius number
    circles: Vec<(usize, usize)>,
    closed: Vec<Closed>,
    /// helper lines: a point and a direction of length 1; one that was deleted keeps its place with the direction 0 0 (doc_helpers.rs)
    aux: Vec<([f64; 2], [f64; 2])>,
    /// one state per line (same numbers as `lines`) and per circle: 0 real, 1 auxiliary (short
    /// dashes), 2 centre line (dash-dot). Both others are never part of an outline. The flag
    /// never changes a number: lines and circles keep their place in drawing order.
    aux_lines: Vec<u8>,
    aux_circles: Vec<u8>,
    /// set for the one command that is being applied: the thing it draws is auxiliary
    next_aux: u8,
    /// named points of the sketch: other rows are fixed to them and joined by them
    marks: Vec<(String, [f64; 2])>,
    /// a flat sheet: the sides that are bent up (flange.rs), and the distance the ends of
    /// neighbouring flanges keep
    flanges: Vec<crate::addons::sheet::flange::Ask>,
    gap: f64,
    len_rule: Vec<Option<usize>>,
    dia_rule: Vec<Option<usize>>,
    freedom: usize,
    /// the regions of the sketch, their ids and the ones it is made of (doc_regions.rs)
    regions: doc_regions::SketchRegions,
    /// the step is a fillet on edges of the body the steps before it make (doc_fillet.rs): it has
    /// no sketch, its height stays None
    fillet: Option<doc_fillet::FilletStep>,
    /// the same for a chamfer on edges; a step has one of the two at most
    bevel: Option<doc_fillet::ChamferStep>,
    /// the same for faces that are deleted (doc_delete.rs)
    gone: Option<doc_delete::DeleteStep>,
    /// the same for faces that are moved
    shift: Option<doc_delete::MoveStep>,
    /// the same for a kept body that cuts, joins or crosses the part (doc_join.rs)
    joined: Option<doc_join::JoinStep>,
    /// a pull whose height counts along the normal of its sketch, wherever that lies (pulling.rs)
    anywhere: bool,
    /// Pull: where it begins, and how far it goes against the normal (stand.rs)
    stand: Stand,
    /// Pull that cuts: right through the part; the height only says which way (and how far that was when it was made)
    through: bool,
    /// per line (same numbers; a line behind the end of the list has none): the piece of a curve it runs along, in the place where it
    /// was drawn (doc_curves.rs). Its bulge is 0 then
    curve: Vec<Option<cadaster_kernel::Span>>,
    /// a step without a sketch: the mirror of the part (or none) at the time when the step was given. Its points and places are those of
    /// the part as it was seen THEN: a mirror that comes later turns the finished body over and does not move them in it. None: a
    /// full file of a version before this one does not say; then it is the mirror that the part has now
    seen: Option<Option<([f64; 3], [f64; 3])>>,
}

/// the hidden negative body of a part: a round hole along the axis of the part, with what
/// its entry looks like
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Negative {
    pub dia: f64,
    pub from: f64,
    pub to: f64,
    pub sink: Sink,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sink {
    None,
    /// a countersink: it starts at `from` with this diameter and narrows to the hole; the
    /// angle is the whole angle of the cone (90 for metric countersunk screws)
    Cone { dia: f64, angle: f64 },
    /// a counterbore: this wide, from `from` - depth to `from`
    Step { dia: f64, depth: f64 },
}

/// which details of negative bodies are cut
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Detail {
    pub holes: bool,
    pub sinks: bool,
    /// the edges of holes get a chamfer this wide (0: none)
    pub chamfer: f64,
}

/// a fastener as the mesh with the real thread needs it (sizes in mm)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Print {
    /// head: 0 none, 1 hexagon (a = across flats, b = height), 2 countersunk (a = head
    /// diameter, b = whole angle), 3 cylinder (a = diameter, b = height); socket: across
    /// flats and depth, 0 = none
    Screw { d: f64, pitch: f64, length: f64, head: u8, a: f64, b: f64, socket: [f64; 2] },
    Nut { d: f64, pitch: f64, across: f64, height: f64 },
}

/// the face of a part a sketch was made on: what is pulled from the sketch goes into that part
#[derive(Clone)]
pub struct OnFace {
    /// the name of the row of the part (a rename changes it, Project)
    pub part: String,
    /// whether a pull adds or cuts when it does not say
    pub op: Op,
    /// the step of its history whose face it is, when the sketch was made so
    on: Option<(usize, Role)>,
}

impl OnFace {
    /// a free sketch that is pulled through a row (through.rs): it adds or cuts, and follows no face
    pub(crate) fn free(op: Op) -> OnFace {
        OnFace { part: String::new(), op, on: None }
    }
}

#[derive(Clone)]
pub struct Doc {
    /// the name of the part, written into the STEP file
    pub name: String,
    /// how finely round faces are cut into flat pieces (see model::build)
    pub quality: [f64; 2],
    /// the height a step gets when none was given yet
    pub default_height: f64,
    pub part: Option<Part>,
    steps: Vec<Step>,
    /// the sketch that is open: commands change this one
    at: usize,
    history: Vec<String>,
    /// a part of a standard (a bolt, a nut, a washer): what it is. Such parts are not cut
    /// by the negative bodies of others
    pub standard: Option<String>,
    /// the library whose command made the part: it says whether the part is protected or stock
    /// (addons/library.rs kind_of)
    pub library: Option<&'static str>,
    /// the library of standard parts and the key of the row of its size table that gave the
    /// numbers (None: they were typed, or it is no part of a library)
    pub made_from: Option<(&'static str, String)>,
    /// a bar of a standard profile: what it was cut from (addons/profiles/bar.rs)
    pub bar: Option<crate::addons::profiles::bar::Bar>,
    /// the hidden negative body of the part: a cylinder around the normal of the first
    /// sketch through its origin: diameter, from, to (mm along the normal). It is cut out
    /// of the other parts of the project
    pub negative: Option<Negative>,
    /// the number of this BODY in the project (parts.rs); None: not given yet, or a sketch. Material, colour, strength,
    /// coating and article number belong to the PART (`Project::items`), not to the body
    pub body: Option<usize>,
    /// the model of a library this body is: its command with every number. Rows of the same model share one body; and the
    /// norm it follows
    pub model: Option<String>,
    pub norm: Option<String>,
    /// the number of the palette colour of a part without a colour of its own: given once,
    /// when the part is made (Project), so deleting another part never changes it
    pub tint: Option<usize>,
    /// a SKETCH, an object of its own: it holds only its lines and is never a body; pulling it
    /// makes or changes parts (Project::pull). Without it: a part, whose steps are its history
    pub free: bool,
    /// a sketch on a face of a part
    pub face: Option<OnFace>,
    /// the thread form for printing: the angle between the flanks in degrees (60 metric)
    pub thread_angle: f64,
    /// what a flange command takes for a side without a flange when angle or height is not
    /// said: [angle, height] (the app sets it from the settings before such a command)
    pub flange_default: [f64; 2],
    /// what the part is for the mesh with the real thread (STL), when it is a fastener
    pub print: Option<Print>,
    /// the negative bodies of other parts that reach this one, in its own coordinates
    drills: Vec<model::Drill>,
    /// the parts that change this one: (c cut, f fuse, m common; the name of the part)
    /// the body is the mirror image of what its sketches make: the plane (a point and its
    /// normal) in the coordinates the body is built in
    pub mirror: Option<([f64; 3], [f64; 3])>,
    pub combined: Vec<(char, String)>,
    /// their bodies, in the coordinates this body is built in
    tools: Vec<model::Tool>,
    /// beside each the holes by numbers it is made of (holes.rs)
    bores: Vec<Vec<crate::project::Bore>>,
    /// this part is a hole by numbers that others are cut with
    pub(crate) bore: Option<crate::project::Bore>,
    /// the body was made by this program run, not read from a full file (that one may not say what `bores` are)
    made_here: bool,
    /// for each of them the name of its part
    tool_names: Vec<String>,
    /// which of them could not be had, and why (the part is gone, it has several bodies ...)
    tools_lost: Option<String>,
    /// why they could not be cut, when they could not
    pub drill_problem: Option<String>,
    /// a library part of several bodies: those beside the one its sketches make (the inner ring and
    /// the balls of a bearing), in the coordinates that body is built in
    pieces: std::sync::Arc<Vec<cadaster_kernel::Body>>,
    /// the body the part starts from when it was read from a STEP file: then the first sketch
    /// stays empty (it only holds the plane the part stands on) and later ones change the body
    pub(crate) read: Option<std::sync::Arc<crate::stepin::ReadPart>>,
    /// the numbers of a vase (addons/vase): `read` is the body made from them, the first sketch only holds its height
    pub(crate) vase: Option<std::sync::Arc<crate::addons::vase::Kept>>,
    /// the numbers of a gear (addons/gears), held like those of a vase
    pub(crate) gear: Option<std::sync::Arc<crate::addons::gears::Kept>>,
    /// the project's copy of the STEP file cannot be read: why (the row stays, without a body)
    pub missing: Option<String>,
    /// the height and kind the last step had before a preview changed them
    before_preview: Option<(Option<f64>, Op, How, f64, Option<Sheet>, [f64; 2], bool, (Stand, bool))>,
    /// the flanges and their gap the first sketch had before a flange preview changed them
    before_flanges: Option<(Vec<crate::addons::sheet::flange::Ask>, f64)>,
    /// the name the body was last made under; None: the last try to make it failed, so the
    /// body that is kept may be an older one
    built_as: Option<String>,
    /// the numbers the body is made with, every time (built_with.rs): the precision of zero of the model and what else was not at its starting value
    pub(crate) with: crate::built_with::With,
    /// the precision that counts where its tools meet it, when they have different ones
    pub(crate) meets: Option<f64>,
    /// what was nearer together than that and was taken as one place when the body was made last
    pub(crate) joined: cadaster_kernel::zero::Joined,
}

#[cfg(test)]
thread_local! {
    /// how often a body was made in this test
    pub(crate) static REBUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// how often a body was made in this test
#[cfg(test)]
pub(crate) fn rebuilds() -> usize {
    REBUILDS.with(|n| n.get())
}

fn nums(w: &[&str]) -> Result<Vec<f64>, String> {
    w.iter().map(|s| s.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(format!("not a number: {s}"))).collect()
}

pub fn short(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// the helper lines of `sketch ... origin_lines on`: U and V through the origin of the sketch
pub(crate) const ORIGIN_LINES: [([f64; 2], [f64; 2]); 2] = [([0.0; 2], [1.0, 0.0]), ([0.0; 2], [0.0, 1.0])];

/// the state of a line or circle (aux_lines, aux_circles) that was deleted. Programs before this one draw it as an auxiliary one
pub(crate) const GONE: u8 = 3;

impl Step {
    fn new(frame: Frame, plane: &str, op: Op) -> Step {
        let mut sk = Sketch::new();
        let o = sk.point(0.0, 0.0);
        sk.rule(Rule::Fix(o, 0.0, 0.0));
        Step { frame, on: None, threads: vec![], plane: plane.to_string(), op, height: None, how: How::Pull, angle: 0.0, leans: vec![], leans_was: None, leans_tried: None, screw: [0.0; 2], sheet: None, sk, lines: vec![], bulge: vec![], circles: vec![], closed: vec![], aux: vec![], aux_lines: vec![], aux_circles: vec![], next_aux: 0, marks: vec![], flanges: vec![], gap: 0.2, len_rule: vec![], dia_rule: vec![], freedom: 0, regions: Default::default(), fillet: None, bevel: None, gone: None, shift: None, joined: None, anywhere: false, stand: Stand::default(), through: false, curve: vec![], seen: None }
    }

    fn line(&self, i: usize) -> ([f64; 2], [f64; 2]) {
        let (a, b) = (self.sk.at(self.lines[i][0]), self.sk.at(self.lines[i][1]));
        ([a.0, a.1], [b.0, b.1])
    }

    /// line i as it runs: straight, an arc, or a piece of a curve
    fn side(&self, i: usize) -> Piece {
        let (a, b) = self.line(i);
        if let Some(s) = self.curve_of(i) {
            return Piece::Curve(s);
        }
        Piece::bulged(a, b, self.bulge[i])
    }

    fn circle(&self, i: usize) -> ([f64; 2], f64) {
        let c = self.sk.at(self.circles[i].0);
        ([c.0, c.1], self.sk.radius(self.circles[i].1))
    }

    /// The number of a line or a circle is its name for good: one that is deleted keeps its place in the lists with the state GONE, so no other
    /// one is numbered anew (what names lines by number, the sizes, leans, region picks and the log, stays right).
    pub(crate) fn line_there(&self, i: usize) -> bool {
        self.aux_lines.get(i).is_some_and(|s| *s != GONE)
    }

    pub(crate) fn circle_there(&self, i: usize) -> bool {
        self.aux_circles.get(i).is_some_and(|s| *s != GONE)
    }

    pub(crate) fn lines_there(&self) -> impl DoubleEndedIterator<Item = usize> + Clone + '_ {
        (0..self.lines.len()).filter(|&i| self.line_there(i))
    }

    pub(crate) fn circles_there(&self) -> impl DoubleEndedIterator<Item = usize> + Clone + '_ {
        (0..self.circles.len()).filter(|&i| self.circle_there(i))
    }

    /// is there a line or circle with this number: else why not
    fn known_piece(&self, circle: bool, i: usize) -> Result<(), String> {
        let (what, n, there) = if circle { ("circle", self.circles.len(), self.circle_there(i)) } else { ("line", self.lines.len(), self.line_there(i)) };
        match (there, i < n) {
            (true, _) => Ok(()),
            (_, true) => Err(format!("there is no {what} {i} any more: it was deleted")),
            (_, false) if n == 0 => Err(format!("there is no {what} in this sketch")),
            _ => Err(format!("there is no {what} {i}: they are 0 to {}", n - 1)),
        }
    }

    /// the numbers of the lines that belong to a chain of points (they were drawn together:
    /// a line belongs to the chain that holds its first point)
    fn lines_of(&self, ids: &[usize]) -> Vec<usize> {
        let mut all: Vec<usize> = self.lines_there().filter(|&l| ids.contains(&self.lines[l][0])).collect();
        // (in the order they run: the arc of a rounded corner has a later number than the line behind it)
        all.sort_by_key(|&l| ids.iter().position(|&q| q == self.lines[l][0]));
        all
    }

    /// auxiliary things are never part of an outline: a closed chain with one auxiliary line
    /// is no outline (no body, no hole, no sheet side), an auxiliary circle makes none
    fn plain_outlines(&self) -> Vec<Outline> {
        self.closed
            .iter()
            .filter_map(|c| match c {
                Closed::Path(p) if self.lines_of(p).iter().any(|&l| self.aux_lines[l] != 0) => None,
                Closed::Path(p) if self.lines_of(p).iter().any(|&l| !self.straight(l)) => Some(Outline::Bent(self.lines_of(p).iter().map(|&l| self.side(l)).collect())),
                Closed::Path(p) => Some(Outline::Path(p.iter().map(|&i| self.sk.at(i)).map(|q| [q.0, q.1]).collect())),
                Closed::Circle(i) if self.aux_circles[*i] != 0 => None,
                Closed::Circle(i) => {
                    let (c, r) = self.circle(*i);
                    Some(Outline::Circle(c, r))
                }
                Closed::Open(_) => None,
            })
            .collect()
    }

    /// why a sketch that has things but no outline has none: the first auxiliary line (or
    /// circle) that stops a chain from being an outline
    fn aux_reason(&self) -> Option<String> {
        self.closed.iter().find_map(|c| match c {
            Closed::Path(p) => self.lines_of(p).into_iter().find(|&l| self.aux_lines[l] != 0).map(|l| format!("line {l} is {}", self.word_of(self.aux_lines[l]))),
            Closed::Circle(i) if self.aux_circles[*i] != 0 => Some(format!("circle {i} is {}", self.word_of(self.aux_circles[*i]))),
            _ => None,
        })
    }

    /// the plate of a flat sheet as its BODY is built: the largest outline, mirrored (y to -y)
    /// when the sheet lies on the other side of its plane (model.rs builds it upside down).
    /// Left and right of a flange count on THIS outline: whoever plans the flanges again (flat
    /// pattern, clashes, unfolding) must take it, not the outline as it is drawn
    fn plate_base(&self) -> Option<Vec<[f64; 2]>> {
        let outlines = self.outlines();
        let Some(Outline::Path(base)) = outlines.iter().max_by(|a, b| crate::model::area(a).total_cmp(&crate::model::area(b))) else { return None };
        let flip = self.sheet.is_some_and(|s| s.flip);
        Some(base.iter().map(|q| if flip { [q[0], -q[1]] } else { *q }).collect())
    }

    // the first open chain of lines: the profile of a bent sheet. Auxiliary lines are not
    // part of it: the first run of real lines is taken
    fn profile(&self) -> Option<Vec<[f64; 2]>> {
        self.closed.iter().find_map(|c| match c {
            Closed::Open(p) if self.lines_of(p).iter().any(|&l| !self.straight(l)) => None,
            Closed::Open(p) => {
                // (in the order of the points: a chain left by a deleted line need not count its lines in that order)
                let flags: Vec<bool> = p.windows(2).map(|w| self.lines_of(p).iter().any(|&l| self.lines[l] == [w[0], w[1]] && self.aux_lines[l] != 0)).collect();
                let from = flags.iter().position(|a| !a)?;
                let to = flags[from..].iter().position(|a| *a).map_or(flags.len(), |n| from + n);
                Some(p[from..=to.min(p.len() - 1)].iter().map(|&i| self.sk.at(i)).map(|q| [q.0, q.1]).collect())
            }
            _ => None,
        })
    }

    /// sets or clears the auxiliary flag of lines or circles (what: "line" or "circle");
    /// the numbers are those of the drawing order
    fn word_of(&self, state: u8) -> &'static str {
        if state == 2 { "a center line" } else { "auxiliary" }
    }

    fn set_aux(&mut self, what: &str, spec: &str, state: u8) -> Result<String, String> {
        let line = what == "line";
        let count = if line { self.lines.len() } else { self.circles.len() };
        let mut list: Vec<usize> = vec![];
        for t in spec.split(|c: char| c == ',' || c.is_whitespace()).filter(|t| !t.is_empty()) {
            let (a, b) = match t.split_once('-') {
                Some((a, b)) => (a.parse::<usize>(), b.parse::<usize>()),
                None => (t.parse::<usize>(), t.parse::<usize>()),
            };
            let (Ok(a), Ok(b)) = (a, b) else { return Err(format!("aux: {t} is not a number of a {what}")) };
            if a > b || b >= count {
                return Err(match count {
                    0 => format!("there is no {what} in this sketch"),
                    n => format!("there is no {what} {t}: the {what}s are 0 to {}", n - 1),
                });
            }
            list.extend(a..=b);
        }
        for &i in &list {
            self.known_piece(!line, i)?;
        }
        if list.is_empty() {
            return Err(format!("aux {what} needs the numbers of the {what}s"));
        }
        for &i in &list {
            match line {
                true => self.aux_lines[i] = state,
                false => self.aux_circles[i] = state,
            }
        }
        // the regions are bounded by real things only: they change with the state
        self.refresh_regions()?;
        let names: Vec<String> = list.iter().map(|i| i.to_string()).collect();
        Ok(format!("{what}{} {} {} {}", if list.len() > 1 { "s" } else { "" }, names.join(", "), if list.len() > 1 { "are" } else { "is" }, match state { 0 => "real again", 1 => "auxiliary now: drawn with short dashes, never part of an outline", _ => "a center line now: drawn dash-dot, never part of an outline" }))
    }

    // a closed chain of lines; a line along an axis stays along it
    fn path(&mut self, p: &[[f64; 2]], closed: bool) -> String {
        self.path_arcs(p, &vec![0.0; p.len()], closed)
    }

    // the same with arcs: `bulge` of the side that starts at each point (0: straight)
    fn path_arcs(&mut self, p: &[[f64; 2]], bulge: &[f64], closed: bool) -> String {
        let ids: Vec<usize> = p.iter().map(|q| self.sk.point(q[0], q[1])).collect();
        for i in 0..ids.len() - (!closed) as usize {
            let j = (i + 1) % ids.len();
            // (the ends of an arc too: the half circles of a slot stay upright)
            if p[i][1] == p[j][1] {
                self.sk.rule(Rule::Level(ids[i], ids[j]));
            } else if p[i][0] == p[j][0] {
                self.sk.rule(Rule::Plumb(ids[i], ids[j]));
            }
            self.lines.push([ids[i], ids[j]]);
            self.bulge.push(bulge[i]);
            self.aux_lines.push(self.next_aux);
            self.len_rule.push(None);
        }
        let count = p.len() - (!closed) as usize;
        self.closed.push(if closed { Closed::Path(ids) } else { Closed::Open(ids) });
        let first = self.lines.len() - count;
        let kind = if self.next_aux == 2 { "center" } else { "auxiliary" };
        let arcs: Vec<String> = (first..self.lines.len()).filter(|&i| self.bulge[i] != 0.0).map(|i| i.to_string()).collect();
        if !arcs.is_empty() {
            let what = match (self.next_aux != 0, closed) {
                (true, true) => format!("{kind} outline"),
                (true, false) => format!("{kind} chain"),
                (false, true) => String::from("outline"),
                (false, false) => String::from("open chain"),
            };
            return format!("{what} with {count} side{} ({first}..{}), {} {}", if count == 1 { "" } else { "s" }, self.lines.len() - 1, if arcs.len() == 1 { "arc" } else { "arcs" }, arcs.join(", "));
        }
        match (self.next_aux != 0, closed) {
            (true, _) if count == 1 => format!("{kind} line {first}"),
            (true, _) => format!("{kind} lines {first}..{}", self.lines.len() - 1),
            (false, true) => format!("outline with {count} lines ({first}..{})", self.lines.len() - 1),
            (false, false) => format!("open chain of {count} line{} ({first}..{})", if count == 1 { "" } else { "s" }, self.lines.len() - 1),
        }
    }

    // a command of the sketch; the answer for the person
    fn apply(&mut self, name: &str, v: &[f64]) -> Result<String, String> {
        let need = |n: usize| if v.len() == n { Ok(()) } else { Err(format!("{name} needs {n} numbers")) };
        let said = match name {
            "rect" => {
                need(4)?;
                if v[0] == v[2] || v[1] == v[3] {
                    return Err(String::from("the rectangle has no size"));
                }
                self.path(&[[v[0], v[1]], [v[2], v[1]], [v[2], v[3]], [v[0], v[3]]], true)
            }
            "poly" => {
                if v.len() < 6 || v.len() % 2 == 1 {
                    return Err(String::from("poly needs at least 3 points"));
                }
                let p: Vec<[f64; 2]> = v.chunks(2).map(|c| [c[0], c[1]]).collect();
                self.path(&p, true)
            }
            // x y bulge of every corner: the bulge is that of the side that starts there
            "polyarc" => {
                if v.len() < 6 || v.len() % 3 != 0 {
                    return Err(String::from("poly with arcs needs at least 2 points"));
                }
                let p: Vec<[f64; 2]> = v.chunks(3).map(|c| [c[0], c[1]]).collect();
                let b: Vec<f64> = v.chunks(3).map(|c| c[2]).collect();
                self.path_arcs(&p, &b, true)
            }
            // the same for an open chain: the bulge of the last point says nothing
            "chainarc" => {
                if v.len() < 6 || v.len() % 3 != 0 {
                    return Err(String::from("chain with arcs needs at least 2 points"));
                }
                let p: Vec<[f64; 2]> = v.chunks(3).map(|c| [c[0], c[1]]).collect();
                let b: Vec<f64> = v.chunks(3).map(|c| c[2]).collect();
                self.path_arcs(&p, &b, false)
            }
            "ngon" => {
                need(5)?;
                let n = v[2] as usize;
                if !(3..=64).contains(&n) || v[2].fract() != 0.0 || v[3] <= 0.0 {
                    return Err(String::from("a polygon needs 3 to 64 sides and a size above 0"));
                }
                let r = v[3] / 2.0 / (std::f64::consts::PI / n as f64).cos();
                let p: Vec<[f64; 2]> = (0..n).map(|i| v[4].to_radians() + i as f64 / n as f64 * std::f64::consts::TAU).map(|a| [v[0] + r * a.cos(), v[1] + r * a.sin()]).collect();
                self.path(&p, true)
            }
            "chain" => {
                if v.len() < 4 || v.len() % 2 == 1 {
                    return Err(String::from("chain needs at least 2 points"));
                }
                let p: Vec<[f64; 2]> = v.chunks(2).map(|c| [c[0], c[1]]).collect();
                self.path(&p, false)
            }
            "circle" => {
                need(3)?;
                if v[2] <= 0.0 {
                    return Err(String::from("the radius must be above 0"));
                }
                let c = self.sk.point(v[0], v[1]);
                let r = self.sk.circle(v[2]);
                self.circles.push((c, r));
                self.aux_circles.push(self.next_aux);
                self.dia_rule.push(None);
                self.closed.push(Closed::Circle(self.circles.len() - 1));
                format!("{}circle {}", match self.next_aux { 0 => "", 1 => "auxiliary ", _ => "center " }, self.circles.len() - 1)
            }
            "aux" => {
                need(4)?;
                let l = v[2].hypot(v[3]);
                if l < num!(length.smallest_size.solids) {
                    return Err(String::from("the helper line has no direction"));
                }
                self.aux.push(([v[0], v[1]], [v[2] / l, v[3] / l]));
                format!("helper line {}", self.aux.len() - 1)
            }
            "moveline" | "movecircle" => {
                need(3)?;
                let i = v[0] as usize;
                let line = name == "moveline";
                if v[0] < 0.0 || v[0].fract() != 0.0 || i >= if line { self.lines.len() } else { self.circles.len() } {
                    return Err(format!("there is no such {}", if line { "line" } else { "circle" }));
                }
                self.known_piece(!line, i)?;
                // a line takes its whole outline with it: the shape stays, the place changes
                let mut points = vec![];
                match line {
                    true => {
                        points = self.lines[i].to_vec();
                        for c in &self.closed {
                            if let Closed::Path(ids) | Closed::Open(ids) = c {
                                if ids.contains(&self.lines[i][0]) {
                                    points = ids.clone();
                                }
                            }
                        }
                    }
                    false => points.push(self.circles[i].0),
                }
                for p in points {
                    let (x, y) = self.sk.at(p);
                    self.sk.move_to(p, x + v[1], y + v[2]);
                }
                format!("moved by {} {} mm", short(v[1]), short(v[2]))
            }
            "len" | "dia" => {
                need(2)?;
                let i = v[0] as usize;
                let count = if name == "len" { self.lines.len() } else { self.circles.len() };
                if v[0] < 0.0 || v[0].fract() != 0.0 || i >= count {
                    return Err(format!("there is no such {}", if name == "len" { "line" } else { "circle" }));
                }
                self.known_piece(name == "dia", i)?;
                if v[1] <= 0.0 {
                    return Err(String::from("a size must be above 0"));
                }
                if name == "len" && self.curve_of(i).is_some() {
                    return Err(format!("line {i} is a piece of a curve ({}): it has no length to set. Draw the curve anew with other numbers", self.curve_word(i)));
                }
                if name == "len" && self.bulge[i] != 0.0 {
                    return Err(format!("line {i} is an arc: it has no length to set. Set the lines beside it (it keeps its angle and follows), or draw the outline anew"));
                }
                let (rule, slot) = match name {
                    "len" => (Rule::Dist(self.lines[i][0], self.lines[i][1], v[1]), &mut self.len_rule[i]),
                    _ => (Rule::Radius(self.circles[i].1, v[1] / 2.0), &mut self.dia_rule[i]),
                };
                match *slot {
                    Some(n) => self.sk.set_rule(n, rule),
                    None => *slot = Some(self.sk.rule(rule)),
                }
                format!("{name} {} = {} mm", i, short(v[1]))
            }
            "curves" | "spline" => self.draw_curves(name, v)?,
            _ => return Err(format!("unknown command: {name}")),
        };
        let r = self.sk.solve();
        match r.status {
            Status::Solved => {}
            Status::Conflict(_) => return Err(String::from("refused: this size contradicts the other sizes")),
            Status::Lost => return Err(String::from("refused: no shape fits these sizes")),
        }
        self.freedom = r.freedom;
        self.curves_kept()?;
        self.refresh_regions()?;
        Ok(said)
    }
}

/// what a vase of two spirals that did not unite cannot do
const PAIR: &str = "the two spirals did not unite and are two bodies in one model, which take no steps, holes or cuts; other numbers may unite them (vase.change), or counter off makes it one vase";

impl Doc {
    pub fn new(name: &str, frame: Frame, plane: &str) -> Doc {
        Doc { name: name.to_string(), quality: [num!(mesh.heuristic.model_new), num!(mesh.heuristic.model_new_2)], default_height: 40.0, part: None, steps: vec![Step::new(frame, plane, Op::New)], at: 0, history: vec![], standard: None, library: None, made_from: None, bar: None, negative: None, body: None, model: None, norm: None, tint: None, free: false, face: None, mirror: None, thread_angle: 60.0, flange_default: [90.0, 50.0], print: None, drills: vec![], combined: vec![], tools: vec![], bores: vec![], bore: None, made_here: true, tool_names: vec![], tools_lost: None, gear: None, drill_problem: None, pieces: Default::default(), read: None, vase: None, missing: None, before_preview: None, before_flanges: None, built_as: None, with: crate::built_with::script(), meets: None, joined: Default::default() }
    }

    /// a part whose body is a solid of a STEP file
    pub(crate) fn from_file(name: &str, read: std::sync::Arc<crate::stepin::ReadPart>, quality: [f64; 2]) -> Result<Doc, String> {
        let mut d = Doc::new(name, model::WORLD, "XY");
        d.quality = quality;
        d.history.push(read.line());
        d.read = Some(read);
        d.rebuild()?;
        Ok(d)
    }

    /// a part whose body is a vase made from these numbers
    pub(crate) fn from_vase(name: &str, kept: crate::addons::vase::Kept, read: std::sync::Arc<crate::stepin::ReadPart>, quality: [f64; 2]) -> Result<Doc, String> {
        let mut d = Doc::new(name, model::WORLD, "XY");
        d.quality = quality;
        d.history.push(String::new());
        d.set_vase(kept, read)?;
        Ok(d)
    }

    /// other numbers for a vase: later steps are laid on the new body
    pub(crate) fn set_vase(&mut self, kept: crate::addons::vase::Kept, read: std::sync::Arc<crate::stepin::ReadPart>) -> Result<(), String> {
        self.cancel_preview();
        // its flat top is the end of the first step, its foot the start: "1 top" follows another height
        (self.steps[0].height, self.steps[0].op) = (Some(kept.height), Op::New);
        self.history[0] = format!("vase.make {}", kept.ask().words());
        (self.read, self.vase) = (Some(read), Some(std::sync::Arc::new(kept)));
        self.rebuild()
    }

    /// a part whose body is a gear made from these numbers
    pub(crate) fn from_gear(name: &str, kept: crate::addons::gears::Kept, read: std::sync::Arc<crate::stepin::ReadPart>, quality: [f64; 2]) -> Result<Doc, String> {
        let mut d = Doc::new(name, model::WORLD, "XY");
        d.quality = quality;
        d.history.push(String::new());
        d.set_gear(kept, read)?;
        Ok(d)
    }

    /// other numbers for a gear, its teeth off or on: later steps are laid on the new body
    pub(crate) fn set_gear(&mut self, kept: crate::addons::gears::Kept, read: std::sync::Arc<crate::stepin::ReadPart>) -> Result<(), String> {
        self.cancel_preview();
        (self.steps[0].height, self.steps[0].op) = (Some(kept.width), Op::New);
        self.history[0] = kept.line();
        (self.read, self.gear) = (Some(read), Some(std::sync::Arc::new(kept)));
        self.rebuild()
    }

    /// nothing that was done to this gear later reaches into its teeth (a gear without teeth: true)
    pub(crate) fn gear_clear(&self) -> bool {
        self.read.as_ref().and_then(|r| r.gear.as_ref()).is_none_or(|g| g.all_clear(&self.steps[0].frame, &self.shapes(), &self.tools, &self.drills))
    }

    /// the part is a read one and no sketch on it is open: there is nothing to draw in
    pub fn on_file(&self) -> bool {
        self.at == 0 && (self.read.is_some() || self.missing.is_some())
    }

    /// how many steps its history has
    pub(crate) fn step_count(&self) -> usize {
        self.steps.len()
    }

    fn step(&self) -> &Step {
        &self.steps[self.at]
    }

    fn step_mut(&mut self) -> &mut Step {
        &mut self.steps[self.at]
    }

    /// the sketches of the part in order, each as a short line; and which one is open
    pub fn sketches(&self) -> (Vec<String>, usize) {
        if let Some(b) = &self.bore {
            return (vec![format!("hole {}", b.words())], self.at);
        }
        let line = |s: &Step| match (s.how, s.height) {
            _ if s.fillet.is_some() => s.fillet.as_ref().map(|f| f.words()).unwrap_or_default(),
            _ if s.bevel.is_some() => s.bevel.as_ref().map(|c| c.words()).unwrap_or_default(),
            _ if s.gone.is_some() => s.gone.as_ref().map(|c| c.words()).unwrap_or_default(),
            _ if s.shift.is_some() => s.shift.as_ref().map(|c| c.words()).unwrap_or_default(),
            _ if s.joined.is_some() => s.joined.as_ref().map(|c| c.words()).unwrap_or_default(),
            (_, None) => String::from("not made into a body yet"),
            (How::Turn, _) if s.screw[1] != 0.0 => format!("helix, pitch {} mm, {} turns", short(s.screw[0]), short(s.screw[1])),
            (How::Turn, _) if s.op == Op::New => String::from("revolve"),
            (How::Turn, _) => format!("revolve {}", s.op.word()),
            (How::Pull, Some(h)) if s.screw[0] != 0.0 => format!("extrude {}{} twisted by {} deg", short(h), s.stand.words(), short(s.screw[0])),
            (How::Chamfer, _) => format!("cone cut {} deg", short(s.angle)),
            (How::Sheet, Some(h)) => match (s.sheet, s.profile().is_some()) {
                (Some(sh), true) if s.screw[0] > 0.0 => format!("sheet {} mm, tray {} x {}", short(sh.t), short(s.screw[0]), short(s.screw[1])),
                (Some(sh), true) => format!("sheet {} mm, profile, length {}", short(sh.t), short(h)),
                (Some(sh), false) => format!("sheet {} mm", short(sh.t)),
                _ => String::from("sheet"),
            },
            (How::Pull, Some(_)) if s.through => format!("extrude cut {THROUGH}{}{}{}", s.stand.words(), if s.angle == 0.0 { String::new() } else { format!(" angle {}", short(s.angle)) }, s.lean_line()),
            (How::Pull, Some(h)) if s.angle == 0.0 => format!("extrude {}{} {}{}", short(h), s.stand.words(), s.op.word(), s.lean_line()),
            (How::Pull, Some(h)) => format!("extrude {}{} {} angle {}{}", short(h), s.stand.words(), s.op.word(), short(s.angle), s.lean_line()),
        };
        let place = |s: &Step| match s.on {
            Some((k, role)) => format!(", on the {} of sketch {}", role.word(self.steps[k].op), k + 1),
            None => String::new(),
        };
        let mut all: Vec<String> = self.steps.iter().map(|s| format!("{}{}", line(s), place(s))).collect();
        if let Some(r) = &self.read {
            all[0] = self.vase.as_ref().map(|v| v.words()).or(self.gear.as_ref().map(|g| g.words())).unwrap_or_else(|| r.line());
        }
        (all, self.at)
    }

    /// why the open sketch has no outline, when an auxiliary thing is the reason
    pub fn no_outline(&self) -> Option<String> {
        self.step().aux_reason()
    }

    /// a sketch that was made into a body but has no outline only because of auxiliary things:
    /// the words that say which
    pub fn aux_problem(&self) -> Option<String> {
        self.steps.iter().filter(|s| s.height.is_some() && s.outlines().is_empty() && s.profile().is_none()).find_map(|s| s.aux_reason()).map(|why| format!("nothing to extrude: {why} and an auxiliary thing makes no outline (aux line N off makes it real again)"))
    }

    /// the plane of the sketch that is being worked on, and its name
    // a circle of a sketch as the cylinder or hole it makes: a point of its axis in the
    // sketch plane, the direction of the pull (length 1), how far it goes, the radius,
    // and whether it is a hole
    fn round(&self, k: usize, circle: usize) -> Option<([f64; 3], [f64; 3], f64, f64, bool)> {
        let s = &self.steps[k];
        let way = self.way(k).filter(|w| *w != 0.0 && s.how == How::Pull)?;
        if !s.circle_there(circle) {
            return None;
        }
        let (c, r) = s.circle(circle);
        let f = self.pull_frame(k);
        // a hole: a cut, or in the first body a circle inside a larger outline
        let larger = s.outlines().iter().any(|o| match o {
            Outline::Circle(_, other) => *other > r + num!(length.same_geometry.solids),
            Outline::Path(_) | Outline::Bent(_) => true,
        });
        // (regions around the circle: a cut leaves a pin there, added material a hole)
        let hole = match (s.op, s.circle_taken(circle)) {
            (Op::Cut, Some(taken)) => taken,
            (Op::Add, Some(taken)) => !taken,
            _ => s.op == Op::Cut || (s.op == Op::New && larger),
        };
        Some((f.at(c[0], c[1], 0.0), f.n.map(|x| x * way.signum()), way.abs(), r, hole))
    }

    /// the circle whose cylinder or hole holds this point of the part: sketch (from 1) and circle
    pub fn round_made_by(&self, point: [f64; 3]) -> Option<(usize, usize)> {
        let mut found = None;
        for k in 0..self.steps.len() {
            for c in 0..self.steps[k].circles.len() {
                let Some((o, axis, len, r, _)) = self.round(k, c) else { continue };
                let d = [0, 1, 2].map(|i| point[i] - o[i]);
                let along = d[0] * axis[0] + d[1] * axis[1] + d[2] * axis[2];
                let off = [0, 1, 2].map(|i| d[i] - axis[i] * along);
                let dist = (off[0] * off[0] + off[1] * off[1] + off[2] * off[2]).sqrt();
                // the mesh lies a little inside the true circle
                if (dist - r).abs() <= num!(march.reach.model_round_made_by_3) + r * num!(march.reach.model_round_made_by_2) && along >= -num!(march.reach.model_round_made_by) && along <= len + num!(march.reach.model_round_made_by) {
                    found = Some((k + 1, c));
                }
            }
        }
        found
    }

    /// the radius of the cylinder or hole of a circle (sketch from 1) and whether it is a hole
    pub fn round_of(&self, sketch: usize, circle: usize) -> Option<(f64, bool)> {
        self.round(sketch.checked_sub(1)?, circle).map(|r| (r.3, r.4))
    }

    /// the axis of the cylinder or hole of a circle (sketch from 1): a point of it and its
    /// direction, in the coordinates of the part
    pub fn axis_of(&self, sketch: usize, circle: usize) -> Option<([f64; 3], [f64; 3])> {
        self.round(sketch.checked_sub(1)?, circle).map(|r| (r.0, r.1))
    }

    /// all thread tags of the part
    pub fn threads(&self) -> Vec<ThreadTag> {
        let mut out = vec![];
        for k in 0..self.steps.len() {
            for &(circle, diameter, pitch, length) in &self.steps[k].threads {
                let Some((o, axis, len, radius, inside)) = self.round(k, circle) else { continue };
                // a bolt is threaded from its free end, a hole from its opening
                let length = length.unwrap_or(len).min(len);
                let (start, axis) = match self.steps[k].op == Op::Cut {
                    true => (o, axis),
                    false => ([0, 1, 2].map(|i| o[i] + axis[i] * len), axis.map(|x| -x)),
                };
                out.push(ThreadTag { sketch: k + 1, circle, start, axis, radius, diameter, pitch, length, inside });
            }
        }
        out
    }

    // the plane of a sketch: its own, or the face of the earlier sketch it lies on
    fn frame_of(&self, k: usize) -> Frame {
        match self.steps[k].on {
            Some((on, role)) if on < k => self.face(on, role).unwrap_or(self.steps[k].frame),
            _ => self.steps[k].frame,
        }
    }

    /// the face of this part that lies in this plane and holds this point (both in the
    /// coordinates of the part), as the sketch that made it (number from 1) and the word
    /// for the face: top, floor or bottom
    pub fn face_made_by(&self, point: [f64; 3], normal: [f64; 3]) -> Option<(usize, &'static str)> {
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let mut found = None;
        for k in 0..self.steps.len() {
            for role in [Role::End, Role::Start] {
                let Some(g) = self.face(k, role) else { continue };
                let d = [0, 1, 2].map(|i| point[i] - g.o[i]);
                if dot(g.n, normal) < 1.0 - num!(angle.parallel.model) || dot(d, g.n).abs() > num!(length.lies_on.model) {
                    continue;
                }
                // the point must lie over an outline of that sketch (a profile has none)
                let f = self.frame_of(k);
                let q = [0, 1, 2].map(|i| point[i] - f.o[i]);
                let (x, y) = (dot(q, f.u), dot(q, f.v));
                let outlines = self.steps[k].outlines();
                let inside = outlines.is_empty()
                    || outlines.iter().any(|o| match o {
                        Outline::Circle(c, r) => (x - c[0]).hypot(y - c[1]) <= *r + num!(length.margin.model_face_made_by),
                        Outline::Bent(w) => crate::regions::winding(w, [x, y]) != 0 || w.iter().any(|p| p.dist([x, y]) <= num!(length.margin.model_face_made_by)),
                        Outline::Path(p) => {
                            let mut odd = false;
                            for i in 0..p.len() {
                                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                                if (a[1] > y) != (b[1] > y) && x < a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) {
                                    odd = !odd;
                                }
                            }
                            odd
                        }
                    });
                if inside {
                    found = Some((k + 1, role.word(self.steps[k].op)));
                }
            }
        }
        found
    }

    pub fn frame(&self) -> Frame {
        self.frame_of(self.at)
    }

    pub fn plane(&self) -> &str {
        &self.step().plane
    }

    /// puts the first sketch (and with it the whole part) onto another plane; the lines of
    /// the sketch keep their numbers
    pub fn lay(&mut self, frame: Frame, plane: &str) -> Result<(), String> {
        self.cancel_preview();
        let was = (self.steps[0].frame, self.steps[0].plane.clone());
        (self.steps[0].frame, self.steps[0].plane) = (frame, plane.to_string());
        if let Err(e) = self.rebuild() {
            (self.steps[0].frame, self.steps[0].plane) = was;
            let _ = self.rebuild();
            return Err(e);
        }
        Ok(())
    }

    /// a flat sheet with sides bent up
    pub fn has_flanges(&self) -> bool {
        !self.steps[0].flanges.is_empty()
    }

    /// the plate of a flat sheet as the flange panel needs it (see addons/sheet/panel.rs);
    /// None: the first step is no flat sheet made of a closed outline of straight lines
    pub fn flange_plate(&self) -> Option<crate::addons::sheet::panel::Plate> {
        let s = self.steps.first()?;
        let sh = s.sheet.filter(|_| s.how == How::Sheet && s.height.is_some() && s.profile().is_none())?;
        let base = s.plate_base()?;
        let f = self.frame_of(0);
        // a sheet on the other side of its plane is built upside down (model.rs, base_frame)
        let frame = if sh.flip { Frame { o: f.o, u: f.u, v: f.v.map(|x| -x), n: f.n.map(|x| -x) } } else { f };
        Some(crate::addons::sheet::panel::Plate { frame, base, t: sh.t, r: sh.r, asks: s.flanges.clone(), gap: s.gap })
    }

    /// flange sides <a>[,<b>...] <words>: the first word is the operation, the rest are
    /// name-value pairs in any order, every one optional: side(s) <list>, angle <deg>, height <mm>
    /// | length <mm>, ends <l> <r>, rim <mm> [in] (0: no rim), inset <l> <r>, slit <mm>, gap
    /// <mm>, priority <n> (the order of bending), level [shortest|longest] (the sides get ONE common height), off (a flag: the sides
    /// are flat again). `sheet.flange gap <mm>` alone sets the gap. What is missing takes the
    /// standard for the case (a side without a flange: the angle and height of the settings,
    /// self.flange_default), and the answer names it. Only the sides are required.
    fn flange_words(&mut self, args: &[&str]) -> Result<String, String> {
        use crate::addons::sheet::flange::Ask;
        // the sides, wherever they stand; the other words go on
        let mut sides: Vec<usize> = vec![];
        let mut rest: Vec<&str> = vec![];
        let mut k = 0;
        while let Some(w) = args.get(k).copied() {
            if w == "side" || w == "sides" {
                let list = args.get(k + 1).ok_or("flange: side needs the number of the side (the lines of the outline count from 0): flange sides 0,3 angle 90 height 50")?;
                for x in list.split(',') {
                    sides.push(x.parse::<usize>().map_err(|_| format!("flange: {x} is not the number of a side (the lines of the outline count from 0)"))?);
                }
                k += 2;
            } else {
                rest.push(w);
                k += 1;
            }
        }
        let words = &rest[..];
        sides.dedup();
        if sides.is_empty() {
            return match words.first() {
                Some(&"gap") if words.len() == 2 => {
                    let g = words[1].replace(',', ".").parse::<f64>().ok().filter(|g| g.is_finite() && *g >= 0.0).ok_or("sheet.flange gap needs the distance in mm")?;
                    let was = self.steps[0].gap;
                    self.steps[0].gap = g;
                    if let Err(e) = self.rebuild() {
                        self.steps[0].gap = was;
                        let _ = self.rebuild();
                        return Err(e);
                    }
                    let body = self.part.as_ref().map_or(String::new(), |p| format!(": volume {:.3} mm3, {} faces", p.volume, p.faces));
                    Ok(format!("neighbouring flanges keep {} mm{body}", short(g)))
                }
                _ => Err(String::from("flange: say which sides, there is no sensible default: flange sides 0,3 angle 90 height 50 (the lines of the outline count from 0)")),
            };
        }
        let was = (self.steps[0].flanges.clone(), self.steps[0].gap);
        let t = self.steps[0].sheet.map_or(0.0, |s| s.t);
        let num = |i: usize| words.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|x| x.is_finite());
        let mut said;
        let mut filled: Vec<String> = vec![];
        if words.contains(&"off") && words.len() > 1 {
            return Err(String::from("flange: off stands alone: flange sides 0,1 off"));
        }
        if words == ["off"] {
            self.steps[0].flanges.retain(|f| !sides.contains(&f.side));
            said = format!("sides {} are flat again", sides.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", "));
        } else {
            let (mut angle, mut size, mut ends, mut rim, mut inset, mut slit, mut priority) = (None, None, None, None, None, None, None);
            let (mut level, mut gap, mut shortest) = (false, None, false);
            let two = |i: usize, what: &str| match (num(i + 1).filter(|x| *x >= 0.0), num(i + 2).filter(|x| *x >= 0.0)) {
                (Some(a), Some(b)) => Ok([a, b]),
                _ => Err(format!("flange: {what} needs two lengths in mm, left and right (seen from outside): {what} 50 100")),
            };
            let mut i = 0;
            while let Some(word) = words.get(i).copied() {
                match word {
                    "angle" => {
                        angle = Some(num(i + 1).ok_or("flange: angle needs the degrees")?);
                        i += 2;
                    }
                    "height" | "length" => {
                        size = Some((word == "height", num(i + 1).filter(|x| *x > 0.0).ok_or("flange: the height or length in mm is missing")?));
                        i += 2;
                    }
                    "ends" => {
                        ends = Some(two(i, "ends")?);
                        i += 3;
                    }
                    "rim" => {
                        let r = num(i + 1).filter(|x| *x >= 0.0).ok_or("flange: rim needs its length in mm (0: no rim)")?;
                        let inward = words.get(i + 2) == Some(&"in");
                        rim = Some((r, inward));
                        i += if inward { 3 } else { 2 };
                    }
                    "inset" => {
                        inset = Some(two(i, "inset")?);
                        i += 3;
                    }
                    "slit" => {
                        slit = Some(num(i + 1).filter(|x| *x >= 0.0).ok_or("flange: slit needs its width in mm")?);
                        i += 2;
                    }
                    "gap" => {
                        gap = Some(num(i + 1).filter(|g| *g >= 0.0).ok_or("flange: gap needs the distance in mm")?);
                        i += 2;
                    }
                    "priority" => {
                        // the order of bending: 1 first, sides with one number together
                        let most = f64::from(crate::addons::sheet::flange::MAX_PRIORITY);
                        priority = Some(num(i + 1).filter(|p| p.fract() == 0.0 && (1.0..=most).contains(p)).ok_or("flange: priority needs a whole number from 1 (1 is bent first, sides with the same number together): priority 2")? as u32);
                        i += 2;
                    }
                    "level" => {
                        level = true;
                        i += 1;
                        match words.get(i).copied() {
                            Some("shortest") => (shortest, i) = (true, i + 1),
                            Some("longest") => i += 1,
                            _ => {}
                        }
                    }
                    other => return Err(format!("flange: {} may follow flange, not {other}", crate::addons::sheet::ops::FLANGE_WORDS)),
                }
            }
            // the common height of `level`: the one given, else the largest the sides have
            let common = match (level, size) {
                (true, Some((_, h))) => Some(h),
                (true, None) => {
                    let hs: Vec<f64> = self.steps[0].flanges.iter().filter(|f| sides.contains(&f.side) && f.by_height).map(|f| f.size).collect();
                    let h = if shortest { hs.iter().copied().fold(f64::INFINITY, f64::min) } else { hs.iter().copied().fold(0.0, f64::max) };
                    if hs.is_empty() || h <= 0.0 {
                        filled.push(format!("height {}", short(self.flange_default[1])));
                        Some(self.flange_default[1])
                    } else {
                        Some(h)
                    }
                }
                _ => None,
            };
            let mut made = vec![];
            let mut next = crate::addons::sheet::flange::next_priority(&self.steps[0].flanges);
            for &side in &sides {
                let ex = self.steps[0].flanges.iter().find(|f| f.side == side).copied();
                let mut a = match ex {
                    Some(a) => a,
                    None => {
                        // a side without a flange: what is not said is the standard
                        if angle.is_none() && !filled.iter().any(|f| f.starts_with("angle")) {
                            filled.push(format!("angle {}", short(self.flange_default[0])));
                        }
                        if size.is_none() && common.is_none() {
                            size = Some((true, self.flange_default[1]));
                            filled.push(format!("height {}", short(self.flange_default[1])));
                        }
                        // every new flange its own number, in the order they are made
                        let number = next;
                        next = (next + 1).min(crate::addons::sheet::flange::MAX_PRIORITY);
                        Ask { side, angle: 0.0, by_height: true, size: 0.0, rim: 0.0, rim_in: false, ends: [0.0; 2], inset: [0.0; 2], slit: 0.0, priority: number }
                    }
                };
                if let Some(v) = angle.or(if ex.is_none() { Some(self.flange_default[0]) } else { None }) {
                    a.angle = v;
                }
                if let Some((h, v)) = size {
                    (a.by_height, a.size) = (h, v);
                }
                if let Some(h) = common {
                    (a.by_height, a.size) = (true, h);
                }
                if let Some(v) = priority {
                    a.priority = v;
                }
                if let Some(v) = ends {
                    a.ends = v;
                }
                if let Some((r, inward)) = rim {
                    (a.rim, a.rim_in) = (r, inward && r > 0.0);
                }
                if let Some(v) = inset {
                    a.inset = v;
                }
                if a.rim <= 0.0 {
                    if a.inset != [0.0; 2] {
                        return Err(String::from("flange: inset shortens the rim, so a rim is needed: rim 50 inset 50 100"));
                    }
                    (a.rim_in, a.slit) = (false, 0.0);
                } else if a.inset == [0.0; 2] {
                    a.slit = 0.0;
                } else if let Some(v) = slit {
                    a.slit = v;
                } else if ex.is_none_or(|e| e.inset == [0.0; 2]) {
                    // the slit beside a short rim is as wide as the sheet is thick unless said
                    a.slit = t;
                }
                made.push(a);
            }
            self.steps[0].flanges.retain(|f| !sides.contains(&f.side));
            self.steps[0].flanges.extend(made);
            self.steps[0].flanges.sort_by_key(|f| f.side);
            if let Some(g) = gap {
                self.steps[0].gap = g;
            }
            said = format!("{} bent up", if sides.len() == 1 { format!("side {} is", sides[0]) } else { format!("sides {} are", sides.iter().map(|s| s.to_string()).collect::<Vec<_>>().join(", ")) });
            if !filled.is_empty() {
                said += &format!(" (standard filled in: {})", filled.join(", "));
            }
        }
        if let Err(e) = self.rebuild() {
            (self.steps[0].flanges, self.steps[0].gap) = was;
            let _ = self.rebuild();
            return Err(e);
        }
        let body = self.part.as_ref().map_or(String::new(), |p| format!(": volume {:.3} mm3, {} faces", p.volume, p.faces));
        let order = crate::addons::sheet::flange::order_words(&self.steps[0].flanges);
        Ok(format!("{said}{body}{}", if order.is_empty() { order } else { format!("; order of bending {order}") }))
    }

    /// shows the plate with these flanges (a side with None: flat) and this gap at once,
    /// without writing anything down (the sides not named keep what the part has written);
    /// a refusal keeps the body that was shown before
    pub fn preview_flanges(&mut self, asks: &[(usize, Option<crate::addons::sheet::flange::Ask>)], gap: f64) -> Result<(), String> {
        if self.flange_plate().is_none() {
            return Err(String::from("flange bends a side of a flat sheet: make the sheet from a closed outline first (Sheet)"));
        }
        let good = (self.steps[0].flanges.clone(), self.steps[0].gap);
        let written = self.before_flanges.get_or_insert_with(|| good.clone()).0.clone();
        self.steps[0].flanges = written.into_iter().filter(|f| !asks.iter().any(|(s, _)| *s == f.side)).collect();
        self.steps[0].flanges.extend(asks.iter().filter_map(|(_, a)| *a));
        self.steps[0].flanges.sort_by_key(|f| f.side);
        self.steps[0].gap = gap;
        let made = self.rebuild();
        if made.is_err() {
            (self.steps[0].flanges, self.steps[0].gap) = good;
            let _ = self.rebuild();
        }
        made
    }

    /// shows the plate with this flange (None: the side flat) and this gap, without writing
    /// anything down; a refusal keeps the body that was shown before. End it with a command
    /// or with cancel_preview.
    pub fn preview_flange(&mut self, side: usize, ask: Option<crate::addons::sheet::flange::Ask>, gap: f64) -> Result<(), String> {
        if self.flange_plate().is_none() {
            return Err(String::from("flange bends a side of a flat sheet: make the sheet from a closed outline first (Sheet)"));
        }
        let good = (self.steps[0].flanges.clone(), self.steps[0].gap);
        if self.before_flanges.is_none() {
            self.before_flanges = Some(good.clone());
        }
        self.steps[0].flanges.retain(|f| f.side != side);
        self.steps[0].flanges.extend(ask);
        self.steps[0].flanges.sort_by_key(|f| f.side);
        self.steps[0].gap = gap;
        let made = self.rebuild();
        if made.is_err() {
            (self.steps[0].flanges, self.steps[0].gap) = good;
            let _ = self.rebuild();
        }
        made
    }

    /// a part nothing was made of yet
    pub fn empty(&self) -> bool {
        !self.free && self.part.is_none() && self.read.is_none() && self.missing.is_none() && self.steps.len() == 1 && self.steps[0].height.is_none() && self.steps[0].closed.is_empty()
    }

    /// a part that is to be made of this whole sketch, as the sketch is now: the frozen copy it
    /// keeps as its history, on the plane `frame` (its own coordinates)
    pub fn snapshot(&self, name: &str, frame: Frame) -> Doc {
        let mut d = self.clone();
        d.cancel_preview();
        d.end_region_choice();
        (d.name, d.free, d.face, d.tint, d.built_as) = (name.to_string(), false, None, None, None);
        d.steps[0].frame = frame;
        d
    }

    /// a sketch on the face the open step of this part lies on (Project makes that step on a copy
    /// of the part first, so the part itself does not change)
    pub fn as_sketch_on(&self, name: &str, part: &str) -> Doc {
        let s = self.step();
        let on = match s.on {
            Some((k, role)) => format!("the {} of {part}", role.word(self.steps[k].op)),
            None => format!("a face of {part}"),
        };
        let mut d = Doc::new(name, self.frame(), &on);
        d.face = Some(OnFace { part: part.to_string(), op: s.op, on: s.on });
        // the border of that face bounds regions of the sketch
        let _ = d.set_border(s.regions.border.clone());
        d
    }

    /// the sketch becomes the next step of the history of this part: a frozen copy, on the plane
    /// `frame` of this part. Lies it still on the face it was made on, the step lies on that face
    pub fn take_step(&mut self, sketch: &Doc, frame: Frame) {
        let mut s = sketch.steps[0].clone();
        let face = sketch.face.as_ref();
        s.frame = frame;
        s.op = face.map_or(Op::Add, |f| f.op);
        let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|k| (a[k] - b[k]).abs() < num!(length.same_point.local));
        s.on = face.and_then(|f| f.on).filter(|(k, role)| *k < self.steps.len() && self.face(*k, *role).is_some_and(|g| near(g.o, frame.o) && near(g.u, frame.u) && near(g.v, frame.v)));
        let word = if s.op == Op::Cut { "cut" } else { "add" };
        self.history.push(match s.on {
            Some((k, role)) => format!("sketch {word} on {} face {}", k + 1, role.word(self.steps[k].op)),
            None => format!("sketch {word} {}", crate::pairs::frame_text(&[frame.o, frame.u, frame.v, frame.n].iter().flatten().map(|v| format!("{v}")).collect::<Vec<_>>())),
        });
        self.history.extend(sketch.history.iter().cloned());
        self.steps.push(s);
        self.at = self.steps.len() - 1;
    }

    /// takes the last step away again (it was only shown); step `at` is the open one after that
    pub fn drop_step(&mut self, at: usize) {
        self.steps.pop();
        self.at = at.min(self.steps.len() - 1);
        // its lines in the history too: a preview writes no pull, so they stand at the end
        let from = self.history.iter().rposition(|l| l.starts_with("sketch add") || l.starts_with("sketch cut"));
        self.history.truncate(from.unwrap_or(self.history.len()));
        let _ = self.rebuild();
    }

    /// the middle of the circle that was drawn last
    pub(crate) fn last_circle(&self) -> Option<[f64; 2]> {
        let s = self.step();
        s.circles_there().next_back().map(|i| s.circle(i).0)
    }

    /// the lines that put the marks of this sketch into another one
    pub fn mark_lines(&self) -> Vec<String> {
        self.marks().iter().map(|(n, p)| format!("mark name {n} at {} {}", p[0], p[1])).collect()
    }

    /// what was said of a part while it was empty (material, colour ...) goes on
    pub fn take_words(&mut self, old: &Doc) {
        (self.tint, self.body, self.standard) = (old.tint, old.body, old.standard.clone());
        (self.negative, self.thread_angle) = (old.negative, old.thread_angle);
        self.history.splice(0..0, old.history.iter().cloned());
    }

    /// the part is no part of a standard any more: an ordinary one, with the same body
    pub fn release(&mut self) {
        (self.standard, self.library, self.made_from, self.bar) = (None, None, None, None);
        (self.model, self.norm) = (None, None);
    }

    /// the body is the one its own steps make: no other part or mirror changed it
    pub fn untouched(&self) -> bool {
        self.combined.is_empty() && self.drills.is_empty() && self.mirror.is_none()
    }

    pub fn height(&self) -> f64 {
        match (self.step().how, self.step().height) {
            (How::Pull, Some(h)) => h,
            _ => self.default_height,
        }
    }

    /// the open sketch is the first one of the part: it makes the body
    pub fn first(&self) -> bool {
        self.at == 0
    }

    /// the open sketch was made into material already
    pub fn made(&self) -> bool {
        self.step().height.is_some()
    }

    pub fn how(&self) -> How {
        self.step().how
    }

    pub fn screw(&self) -> [f64; 2] {
        self.step().screw
    }

    pub fn angle(&self) -> f64 {
        self.step().angle
    }

    /// the sheet of the open sketch and how far its profile is pulled, when it is a sheet
    pub fn sheet(&self) -> Option<(Sheet, f64)> {
        let s = self.step();
        s.sheet.filter(|_| s.how == How::Sheet).zip(s.height)
    }

    /// the thickness of the sheet the part is made of, without what an open panel only shows
    pub(crate) fn sheet_kept(&self) -> Option<f64> {
        let s = self.steps.first()?;
        let (how, sheet) = match &self.before_preview {
            Some(b) if self.at == 0 => (b.2, b.4),
            _ => (s.how, s.sheet),
        };
        sheet.filter(|_| how == How::Sheet).map(|s| s.t)
    }

    /// the thickness of the sheet the body of now is made of, an open panel included
    pub(crate) fn sheet_drawn(&self) -> Option<f64> {
        self.steps.first().filter(|s| s.how == How::Sheet)?.sheet.map(|s| s.t)
    }

    /// the flanges of the plate and their gap, without what an open panel only shows
    pub(crate) fn flanges_kept(&self) -> (&[crate::addons::sheet::flange::Ask], f64) {
        match (&self.before_flanges, self.steps.first()) {
            (Some(b), _) => (&b.0, b.1),
            (None, Some(s)) => (&s.flanges, s.gap),
            _ => (&[], 0.0),
        }
    }

    /// how the sheet of the first step is folded, for the picture of its unfolding
    /// (addons/sheet/unfold.rs); None: no sheet, or a flat one
    pub(crate) fn bent_sheet(&self) -> Option<crate::addons::sheet::unfold::Record> {
        use crate::addons::sheet::unfold::{Record, RecordKind};
        let s = self.steps.first().filter(|_| !self.on_file())?;
        let (sheet, length) = (s.sheet.filter(|_| s.how == How::Sheet)?, s.height?);
        let kind = match s.profile() {
            Some(chain) if s.screw[0] > 0.0 && s.screw[1] > 0.0 => RecordKind::Tray { chain, size: s.screw },
            Some(chain) => RecordKind::Profile { chain, length },
            None if s.flanges.is_empty() => return None,
            None => RecordKind::Plate { base: s.plate_base()?, asks: s.flanges.clone(), gap: s.gap },
        };
        Some(Record { sheet, kind, mirror: self.mirror })
    }

    /// the first step of the part is a sheet (flat plate or bent profile): a sheet-metal part
    pub fn starts_as_sheet(&self) -> bool {
        self.steps.first().is_some_and(|s| s.sheet.is_some() && s.how == How::Sheet)
    }

    /// the open sketch has an open chain of lines
    pub fn has_profile(&self) -> bool {
        self.step().profile().is_some()
    }


    pub fn op(&self) -> Op {
        self.step().op
    }


    /// how many ways the sketch can still move
    pub fn freedom(&self) -> usize {
        self.step().freedom
    }

    pub fn line_count(&self) -> usize {
        self.step().lines.len()
    }

    /// the lines that are there: numbers of deleted ones are left out (line_count is the highest number and one)
    pub(crate) fn lines_there(&self) -> impl DoubleEndedIterator<Item = usize> + Clone + '_ {
        self.step().lines_there()
    }

    pub(crate) fn circles_there(&self) -> impl DoubleEndedIterator<Item = usize> + Clone + '_ {
        self.step().circles_there()
    }

    pub(crate) fn line_there(&self, i: usize) -> bool {
        self.step().line_there(i)
    }

    pub(crate) fn circle_there(&self, i: usize) -> bool {
        self.step().circle_there(i)
    }

    /// no line and no circle is there
    pub(crate) fn nothing_drawn(&self) -> bool {
        self.lines_there().next().is_none() && self.circles_there().next().is_none()
    }

    pub fn circle_count(&self) -> usize {
        self.step().circles.len()
    }

    pub(crate) fn line_piece(&self, i: usize) -> Piece {
        self.step().side(i)
    }

    pub fn line(&self, i: usize) -> ([f64; 2], [f64; 2]) {
        self.step().line(i)
    }

    /// the radius of line i when it is an arc
    pub fn arc_radius(&self, i: usize) -> Option<f64> {
        match self.step().side(i) {
            Piece::Arc { r, .. } => Some(r),
            Piece::Seg(..) | Piece::Curve(_) => None,
        }
    }

    /// line i as it is drawn: its two ends, with points between them when it is an arc
    pub fn line_points(&self, i: usize) -> Vec<[f64; 2]> {
        self.step().side(i).points(num!(angle.mesh_step.model_arc_step))
    }

    /// where the size of line i is written: its middle
    pub fn line_middle(&self, i: usize) -> [f64; 2] {
        self.step().side(i).middle()
    }

    pub fn circle(&self, i: usize) -> ([f64; 2], f64) {
        self.step().circle(i)
    }

    /// a sketch for drawing: its plane, its lines and its circles
    #[allow(clippy::type_complexity)]
    pub fn drawn(&self) -> (Frame, Vec<([f64; 2], [f64; 2])>, Vec<([f64; 2], f64)>) {
        self.drawn_with(true)
    }

    /// the same, with the auxiliary lines and circles or without them
    #[allow(clippy::type_complexity)]
    pub(crate) fn drawn_with(&self, aux: bool) -> (Frame, Vec<([f64; 2], [f64; 2])>, Vec<([f64; 2], f64)>) {
        let s = self.step();
        (self.frame(), s.lines_there().filter(|&i| aux || self.line_state(i) == 0).flat_map(|i| s.side(i).points(num!(angle.mesh_step.model_arc_step)).windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()).collect(), s.circles_there().filter(|&i| aux || self.circle_state(i) == 0).map(|i| s.circle(i)).collect())
    }

    /// the closed outlines of the open sketch as separate pieces: each an outer outline
    /// with the outlines that lie directly in it (its holes). An outline inside a hole
    /// is a piece of its own again.
    pub fn islands(&self) -> Vec<(Outline, Vec<Outline>)> {
        let all = self.step().outlines();
        let point = |o: &Outline| match o {
            Outline::Path(p) => p[0],
            Outline::Circle(c, r) => [c[0] + r, c[1]],
            Outline::Bent(w) => w[0].start(),
        };
        let holds = |o: &Outline, q: [f64; 2]| match o {
            Outline::Circle(c, r) => (q[0] - c[0]).hypot(q[1] - c[1]) < *r,
            Outline::Bent(w) => crate::regions::winding(w, q) != 0,
            Outline::Path(p) => {
                let mut inside = false;
                for i in 0..p.len() {
                    let (a, b) = (p[i], p[(i + 1) % p.len()]);
                    if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                        inside = !inside;
                    }
                }
                inside
            }
        };
        // how many other outlines an outline lies in
        let depth: Vec<usize> = (0..all.len()).map(|i| (0..all.len()).filter(|&j| j != i && holds(&all[j], point(&all[i]))).count()).collect();
        let mut out = vec![];
        for i in (0..all.len()).filter(|&i| depth[i] % 2 == 0) {
            let holes = (0..all.len()).filter(|&j| depth[j] == depth[i] + 1 && holds(&all[i], point(&all[j]))).map(|j| all[j].clone()).collect();
            out.push((all[i].clone(), holes));
        }
        out
    }

    /// the name of the plane the open sketch lies on
    /// how the first sketch made the body, for add-ons that read the shape of a part (the
    /// sheet box): its outlines, height (None: not made), how, draft angle, twist, frame in
    /// the coordinates of the part, and whether a later sketch adds or cuts anything
    pub(crate) fn made_by(&self) -> (Vec<Outline>, Option<f64>, How, f64, [f64; 2], Frame, bool) {
        let s = &self.steps[0];
        (s.outlines(), s.span(), s.how, s.leans.iter().map(|l| l.degrees(s.span().unwrap_or(1.0))).find(|a| *a != 0.0).unwrap_or(s.angle), s.screw, self.pull_frame(0), self.steps[1..].iter().any(|s| s.height.is_some()))
    }

    pub fn plane_name(&self) -> String {
        self.step().plane.clone()
    }

    /// the named points of the open sketch
    pub fn marks(&self) -> &[(String, [f64; 2])] {
        &self.step().marks
    }

    /// the names of all named points of the sketches of this part
    pub(crate) fn every_mark(&self) -> Vec<String> {
        self.steps.iter().flat_map(|s| s.marks.iter().map(|m| m.0.clone())).collect()
    }

    /// a named point of any sketch of the part: where it lies and the normal of its sketch
    /// plane, in the coordinates of the part
    pub fn mark(&self, name: &str) -> Option<([f64; 3], [f64; 3])> {
        (0..self.steps.len()).find_map(|k| {
            let (_, p) = self.steps[k].marks.iter().find(|m| m.0 == name)?;
            let f = self.frame_of(k);
            Some((f.at(p[0], p[1], 0.0), f.n))
        })
    }

    /// a new sketch with origin_lines on: two helper lines, ordinary ones from here on
    pub(crate) fn put_origin_lines(&mut self) {
        self.step_mut().aux.extend(ORIGIN_LINES);
    }

    /// the helper lines that are there (their numbers: `helpers` in doc_helpers.rs)
    pub fn aux(&self) -> Vec<([f64; 2], [f64; 2])> {
        self.helpers().into_iter().map(|h| h.1).collect()
    }

    /// true: line (circle) i of the open sketch is auxiliary
    /// (a centre line is one too: both are left out of outlines)
    pub fn line_aux(&self, i: usize) -> bool {
        self.line_state(i) != 0
    }

    pub fn circle_aux(&self, i: usize) -> bool {
        self.circle_state(i) != 0
    }

    /// 0 real, 1 auxiliary, 2 centre line
    pub fn line_state(&self, i: usize) -> u8 {
        self.step().aux_lines.get(i).copied().unwrap_or(0)
    }

    pub fn circle_state(&self, i: usize) -> u8 {
        self.step().aux_circles.get(i).copied().unwrap_or(0)
    }

    /// the auxiliary things of the open sketch for `list`: lines, circles, helper lines
    pub fn aux_summary(&self) -> String {
        let s = self.step();
        let nums = |v: &[u8], k: u8| v.iter().enumerate().filter(|(_, a)| **a == k).map(|(i, _)| i.to_string()).collect::<Vec<_>>().join(",");
        let mut parts = vec![];
        for (k, kind) in [(1u8, "auxiliary"), (2, "center")] {
            if s.aux_lines.contains(&k) {
                parts.push(format!("{kind} lines {}", nums(&s.aux_lines, k)));
            }
            if s.aux_circles.contains(&k) {
                parts.push(format!("{kind} circles {}", nums(&s.aux_circles, k)));
            }
        }
        if !self.helpers().is_empty() {
            let h: Vec<String> = self.helpers().iter().map(|(i, (p, d))| format!("{i}: through {} {} dir {} {}", short(p[0]), short(p[1]), short(d[0]), short(d[1]))).collect();
            parts.push(format!("helper lines {}", h.join("; ")));
        }
        parts.join("; ")
    }

    /// true: the size of this line (circle) was set by the person
    pub fn line_sized(&self, i: usize) -> bool {
        self.step().len_rule[i].is_some()
    }

    pub fn circle_sized(&self, i: usize) -> bool {
        self.step().dia_rule[i].is_some()
    }

    /// all corners and centers, for snapping
    pub fn points(&self) -> Vec<[f64; 2]> {
        let s = self.step();
        let mut out = vec![[0.0, 0.0]];
        out.extend(s.lines_there().map(|l| s.sk.at(s.lines[l][0])).map(|p| [p.0, p.1]));
        out.extend(s.circles_there().map(|c| s.sk.at(s.circles[c].0)).map(|p| [p.0, p.1]));
        // (the last point of an open curve begins no line)
        out.extend(s.lines_there().filter(|&i| s.curve_of(i).is_some()).map(|i| s.line(i).1));
        out
    }

    /// the middle of the sketch on its plane (where the pull arrow stands)
    pub fn sketch_middle(&self) -> [f64; 2] {
        let p = self.points();
        let n = (p.len() - 1).max(1) as f64;
        [p[1..].iter().map(|q| q[0]).sum::<f64>() / n, p[1..].iter().map(|q| q[1]).sum::<f64>() / n]
    }

    /// half the side of the square piece of the plane that holds the whole sketch
    /// the piece of the sketch plane that is shown: x0, y0, x1, y1 in mm of the sketch.
    /// An empty sketch: from -`below` to `above` both ways. Else the box of the geometry and
    /// the origin, on every side wider by `margin` mm or by `part` of the size of the
    /// geometry in that direction, whichever is more.
    pub fn plane_box(&self, below: f64, above: f64, margin: f64, part: f64) -> [f64; 4] {
        let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
        let mut take = |p: [f64; 2], r: f64| {
            for i in 0..2 {
                lo[i] = lo[i].min(p[i] - r);
                hi[i] = hi[i].max(p[i] + r);
            }
        };
        for i in self.lines_there() {
            self.line_points(i).into_iter().for_each(|p| take(p, 0.0));
        }
        for i in self.circles_there() {
            let (c, r) = self.circle(i);
            take(c, r);
        }
        if lo[0] > hi[0] {
            return [-below, -below, above, above];
        }
        let grow = [0, 1].map(|i| margin.max((hi[i] - lo[i]) * part));
        [lo[0].min(0.0) - grow[0], lo[1].min(0.0) - grow[1], hi[0].max(0.0) + grow[0], hi[1].max(0.0) + grow[1]]
    }

    /// how far that piece reaches from the origin of the sketch
    pub fn plane_half(&self, below: f64, above: f64, margin: f64, part: f64) -> f64 {
        self.plane_box(below, above, margin, part).iter().fold(0.0, |m, x| m.max(x.abs()))
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    // the body from all steps that are pulled
    fn shapes(&self) -> Vec<Shape> {
        self.shapes_to(self.steps.len())
    }

    // the same from the first `count` steps
    fn shapes_to(&self, count: usize) -> Vec<Shape> {
        self.steps.iter().enumerate().take(count).filter(|(k, _)| *k > 0 || (self.vase.is_none() && self.gear.is_none())).filter_map(|(k, s)| s.span().or(s.fillet.as_ref().filter(|f| !f.off).map(|_| 0.0)).or(s.bevel.as_ref().filter(|c| !c.off).map(|_| 0.0)).or(s.gone.as_ref().map(|_| 0.0)).or(s.shift.as_ref().map(|_| 0.0)).or(s.joined.as_ref().map(|_| 0.0)).map(|h| Shape { step: k, round: self.rounding(k), bevel: self.beveling(k), gone: self.removal(k), shift: self.shifting(k), joined: self.joining(k), outlines: s.outlines(), pieces: s.lean_pieces(), walls: s.outline_walls(), over: s.over_edge() || s.lean_over(), leans: s.sides_on(), height: h, frame: self.pull_frame(k), anywhere: s.anywhere, through: s.through.then(|| s.stand.two_sided()), cut: s.op == Op::Cut, how: s.how, angle: s.angle, screw: s.screw, profile: s.profile(), sheet: s.sheet, flanges: s.flanges.clone(), gap: s.gap })).collect()
    }

    /// the body once more, its round faces cut this finely (chord in mm): for printing
    pub fn fine(&self, chord: f64) -> Result<Option<Part>, String> {
        let _numbers = crate::built_with::makes(&self.with, self.meets.unwrap_or(self.with.zero));
        let shapes = self.shapes();
        // (a pair is not cut: make_body)
        let (drills, tools) = if self.apart() { (&[][..], crate::project::Tools::default()) } else { (&self.drills[..], self.armed()) };
        if let Some(r) = &self.read {
            let p = crate::stepin::build(r, &self.steps[0].frame, &shapes, [0.0, chord.max(num!(mesh.chord.model_fine))], drills, tools, self.mirror)?;
            return match p.read.as_ref().and_then(|r| r.boxed.clone()) {
                Some(why) => Err(format!("{}: no triangles can be made: {why}", self.name)),
                None => Ok(Some(p)),
            };
        }
        match shapes.is_empty() {
            true => Ok(None),
            false => model::build_with(&shapes, &self.pieces, &self.name, [0.0, chord.max(num!(mesh.chord.model_fine))], &self.drills, self.armed(), self.mirror).map(Some),
        }
    }

    /// of a part that starts from a body made by numbers: the plane it stands on, its mirror, and whether nothing was done to that
    /// body later (no step, cut or hole)
    #[allow(clippy::type_complexity)]
    pub(crate) fn stands(&self) -> (model::Frame, Option<([f64; 3], [f64; 3])>, bool) {
        (self.steps[0].frame, self.mirror, self.shapes().is_empty() && self.drills.is_empty() && self.tools.is_empty())
    }

    // after a command that changed only the open sketch. `used`: the sketch is part of the body
    // (it is pulled, turned, a sheet ...; see shapes()). A sketch without a height gives the
    // body nothing and no other sketch lies on it (face() has none for it), so the body stays as
    // it is, unless the last try to make it failed or it still carries an old name in its STEP text
    fn sketch_changed(&mut self, used: bool) -> Result<(), String> {
        let current = self.built_as.as_ref().is_some_and(|n| self.read.is_some() || *n == self.name);
        if used || !current { self.rebuild() } else { Ok(()) }
    }

    /// the further bodies of a library part (see `pieces`)
    pub(crate) fn set_pieces(&mut self, pieces: Vec<cadaster_kernel::Body>) -> Result<(), String> {
        self.pieces = std::sync::Arc::new(pieces);
        self.rebuild()
    }

    /// what the script says now counts for this model from here on, but for its precision of zero, which is its own
    pub(crate) fn take_script(&mut self) {
        let now = crate::built_with::script();
        (self.with.own, self.with.between) = (now.own, now.between);
    }

    /// another precision of zero: the body is made again with it. An error: it cannot be, and the caller puts the old model back
    pub(crate) fn take_zero(&mut self, zero: f64) -> Result<(), String> {
        self.with.zero = zero;
        // (what counts with its tools is found again when they are handed to it: `meet`)
        self.meets = None;
        self.tools.clear();
        if self.part.is_some() { self.rebuild() } else { Ok(()) }
    }

    /// the precisions of the models that are its tools: when another one counts now, the body is made again (`set_tools`, which follows)
    pub(crate) fn meet(&mut self, others: &[f64]) {
        let was = self.meets.unwrap_or(self.with.zero);
        let m = self.with.meets(others.iter().copied());
        // (said also where it is its own that counts: two different ones have met)
        self.meets = others.iter().any(|z| *z != self.with.zero).then_some(m);
        if m != was {
            self.tools.clear();
        }
    }

    /// how many bodies the part has
    pub(crate) fn body_count(&self) -> usize {
        // (two spirals of a vase that did not unite lie in one body as two shells)
        usize::from(self.part.is_some()) + self.pieces.len() + usize::from(self.part.is_some() && self.apart())
    }

    /// a vase of two spirals that did not unite: two bodies in one part
    pub(crate) fn apart(&self) -> bool {
        self.vase.as_ref().is_some_and(|v| v.apart.is_some())
    }

    fn rebuild(&mut self) -> Result<(), String> {
        #[cfg(test)]
        REBUILDS.with(|n| n.set(n.get() + 1));
        (self.built_as, self.made_here) = (None, true);
        // (with its own numbers, whatever the program or another model has: built_with.rs)
        let _numbers = crate::built_with::makes(&self.with, self.meets.unwrap_or(self.with.zero));
        self.borders_after()?;
        let (made, joined) = crate::combining::joining(|| crate::times::of("make_body", || self.make_body()));
        made?;
        self.joined = joined;
        // (a STEP file says how far its corners may lie apart)
        let zero = self.meets.unwrap_or(self.with.zero);
        if let Some(r) = self.part.as_mut().and_then(|p| p.read.as_mut()).filter(|r| r.uncertainty < zero) {
            std::sync::Arc::make_mut(r).uncertainty = zero;
        }
        // a fillet keeps what its edges are: later it is laid on the same ones or refused
        for r in self.part.iter().flat_map(|p| &p.rounds) {
            if let Some(f) = &mut self.steps[r.step].fillet {
                f.picks = r.picks.clone();
            }
            if let Some(c) = &mut self.steps[r.step].bevel {
                (c.picks, c.other) = (r.picks.clone(), r.other.clone());
            }
        }
        self.removed();
        self.built_as = Some(self.name.clone());
        Ok(())
    }

    fn make_body(&mut self) -> Result<(), String> {
        if let Some(why) = self.aux_problem() {
            return Err(why);
        }
        let shapes = self.shapes();
        if self.apart() && !shapes.is_empty() {
            return Err(format!("{} is a pair: {PAIR}", self.name));
        }
        if let (true, Some(r)) = (self.apart(), &self.read) {
            let mut p = crate::stepin::build(r, &self.steps[0].frame, &shapes, self.quality, &[], Default::default(), self.mirror)?;
            if !(self.drills.is_empty() && self.tools.is_empty()) {
                p.not_cut = Some(String::from(PAIR));
                p.tools_failed = true;
            }
            self.drill_problem = crate::combining::problems(&self.tools_lost, &self.tool_names, &p);
            self.part = Some(p);
            return Ok(());
        }
        if let Some(r) = &self.read {
            let p = crate::stepin::build(r, &self.steps[0].frame, &shapes, self.quality, &self.drills, self.armed(), self.mirror)?;
            self.drill_problem = crate::combining::problems(&self.tools_lost, &self.tool_names, &p);
            self.part = Some(p);
            return Ok(());
        }
        self.part = match shapes.is_empty() {
            true => {
                self.drill_problem = None;
                None
            }
            false => {
                let p = model::build_with(&shapes, &self.pieces, &self.name, self.quality, &self.drills, self.armed(), self.mirror)?;
                self.drill_problem = crate::combining::problems(&self.tools_lost, &self.tool_names, &p);
                Some(p)
            }
        };
        Ok(())
    }

    /// the flat blank of a tray: its outline (a closed polygon in mm; curved where a corner
    /// cut-out runs over a bend), the centre lines of the bends (point and direction),
    /// the sheet, and the size of the floor. None: this part is not a tray.
    /// How it is laid out: along every side the sheet is developed by the fibre that
    /// keeps its length (straight parts as they are, a bend as angle x (r + k t)). At
    /// every place of that development the blank is as wide as the NARROWER face of the
    /// folded wall there (the folded walls then touch along one edge and nowhere run into
    /// each other), less `gap` / 2 at both ends, so neighbouring walls stand `gap` apart.
    pub fn tray_flat(&self, gap: f64) -> Option<Result<(Vec<[f64; 2]>, Vec<([f64; 2], [f64; 2])>, Sheet, [f64; 2]), String>> {
        let s = self.steps.first()?;
        // a plate with flanges: the kernel lays every wall and rim flat beside the plate
        if let (Some(sh), false, true) = (s.sheet, s.flanges.is_empty(), s.how == How::Sheet) {
            let Some(base) = &s.plate_base() else {
                return Some(Err(String::from("the plate has no outline of straight lines")));
            };
            let made = crate::addons::sheet::flange::plan(base, sh.t, sh.r, s.gap, &s.flanges).and_then(|f| {
                cadaster_kernel::develop(base, sh.t, &f, sh.k).map_err(|e| match e {
                    cadaster_kernel::Refusal::SelfOverlap => String::from("laid flat the flanges would lie on each other: this shape cannot be cut from one sheet"),
                    e => format!("the kernel refused the flat pattern: {e:?}"),
                })
            });
            return Some(made.map(|mut b| {
                // back into the coordinates of the sketch (the blank turned over)
                if sh.flip {
                    b.outline.iter_mut().for_each(|q| q[1] = -q[1]);
                    b.outline.reverse();
                    b.bends.iter_mut().for_each(|x| (x.0[1], x.1[1]) = (-x.0[1], -x.1[1]));
                }
                let (lo, hi) = b.outline.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |(lo, hi), q| ([lo[0].min(q[0]), lo[1].min(q[1])], [hi[0].max(q[0]), hi[1].max(q[1])]));
                (b.outline.clone(), b.bends.iter().map(|x| (x.0, [x.1[0] - x.0[0], x.1[1] - x.0[1]])).collect(), sh, [hi[0] - lo[0], hi[1] - lo[1]])
            }));
        }
        let (sh, chain) = (s.sheet.filter(|_| s.how == How::Sheet && s.screw[0] > 0.0)?, s.profile()?);
        let (w, dp) = (s.screw[0], s.screw[1]);
        let n = chain.len();
        if n < 3 {
            return Some(Err(String::from("the profile of the tray has no bend")));
        }
        // the material lies on the left of the chain (flip: on the right)
        let side = if sh.flip { -1.0 } else { 1.0 };
        let heading = |i: usize| (chain[i + 1][1] - chain[i][1]).atan2(chain[i + 1][0] - chain[i][0]);
        let length = |i: usize| (chain[i + 1][0] - chain[i][0]).hypot(chain[i + 1][1] - chain[i][1]);
        // at corner i (1..n-1): the turn, the radius of the chain face and of the far face
        let turn = |i: usize| {
            let mut a = heading(i) - heading(i - 1);
            while a > std::f64::consts::PI {
                a -= std::f64::consts::TAU;
            }
            while a < -std::f64::consts::PI {
                a += std::f64::consts::TAU;
            }
            a
        };
        let radii = |i: usize| if turn(i) * side > 0.0 { (sh.r + sh.t, sh.r) } else { (sh.r, sh.r + sh.t) };
        let setback = |i: usize| if i == 0 || i == n - 1 { 0.0 } else { radii(i).0 * (turn(i).abs() / 2.0).tan() };
        // (developed distance q from the edge line of the floor, the smaller outward
        // coordinate u of the two faces there); q = u on the floor
        let mut run: Vec<[f64; 2]> = vec![];
        let mut bends: Vec<f64> = vec![];
        let mut q = chain[0][0];
        for i in 0..n - 1 {
            let (h, len) = (heading(i), length(i) - setback(i) - setback(i + 1));
            if len < -num!(length.margin.model_face_made_by) {
                return Some(Err(format!("line {} of the profile is too short for its bends", i + 1)));
            }
            let (du, nu) = (h.cos(), -h.sin() * side);
            let from = [chain[i][0] + du * setback(i), chain[i][1] + h.sin() * setback(i)];
            let far = (sh.t * nu).min(0.0);
            run.push([q, from[0] + far]);
            q += len;
            run.push([q, from[0] + du * len + far]);
            if i + 1 < n - 1 {
                // the bend at corner i + 1
                let (a, (rc, rf)) = (turn(i + 1), radii(i + 1));
                let to_centre = a.signum();
                let end = [from[0] + du * len, from[1] + h.sin() * len];
                let centre = [end[0] - h.sin() * rc * to_centre, end[1] + h.cos() * rc * to_centre];
                // the fibre that keeps its length: k of the thickness from the inside of the bend
                let neutral = sh.r + sh.k * sh.t;
                let pieces = ((a.abs().to_degrees() / 3.0).ceil() as usize).max(8);
                bends.push(q + a.abs() * neutral / 2.0);
                for j in 1..=pieces {
                    let f = a * j as f64 / pieces as f64;
                    // the direction from the centre to the faces, turned along the bend
                    let e = [(h + f).sin() * to_centre, -(h + f).cos() * to_centre];
                    let u = (centre[0] + rc * e[0]).min(centre[0] + rf * e[0]);
                    run.push([q + a.abs() * neutral * j as f64 / pieces as f64, u]);
                }
                q += a.abs() * neutral;
                run.pop();
            }
        }
        // the part of the floor that belongs to the profile is the floor itself: start
        // where the first bend starts
        let start = -setback(1);
        let run: Vec<[f64; 2]> = run.into_iter().filter(|p| p[0] >= start - num!(length.margin.model_face_made_by)).collect();
        let sides = [([0.0, 0.0], [1.0, 0.0], [0.0, -1.0], w), ([w, 0.0], [0.0, 1.0], [1.0, 0.0], dp), ([w, dp], [-1.0, 0.0], [0.0, 1.0], w), ([0.0, dp], [0.0, -1.0], [-1.0, 0.0], dp)];
        let (mut outline, mut lines): (Vec<[f64; 2]>, Vec<([f64; 2], [f64; 2])>) = (vec![], vec![]);
        for (o, along, out, len) in sides {
            let at = |p: &[f64; 2], end: f64| {
                let half = (len / 2.0 + p[1] - gap / 2.0).max(0.0);
                let a = len / 2.0 + end * half;
                [o[0] + along[0] * a + out[0] * p[0], o[1] + along[1] * a + out[1] * p[0]]
            };
            outline.extend(run.iter().map(|p| at(p, -1.0)));
            outline.extend(run.iter().rev().map(|p| at(p, 1.0)));
            lines.extend(bends.iter().map(|b| ([o[0] + out[0] * b, o[1] + out[1] * b], along)));
        }
        // points that fall on one spot are one point
        outline.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < num!(length.same_point.model_find));
        if outline.len() > 1 && (outline[0][0] - outline[outline.len() - 1][0]).hypot(outline[0][1] - outline[outline.len() - 1][1]) < num!(length.same_point.model_find) {
            outline.pop();
        }
        Some(Ok((outline, lines, sh, [w, dp])))
    }

    /// the negative body of this part in its own coordinates, with the wished details
    pub fn negative_body(&self, detail: Detail) -> Option<model::Drill> {
        let n = self.negative.filter(|_| detail.holes)?;
        let first = self.steps.first()?;
        let f = first.frame;
        // a turned part has its axis along the V of its sketch
        let dir = if first.how == How::Turn && first.height.is_some() { f.v } else { f.n };
        let r = n.dia / 2.0;
        let mut profile = vec![];
        match n.sink {
            Sink::Cone { dia, angle } if detail.sinks && dia / 2.0 > r && angle > 0.0 && angle < 180.0 => {
                let deep = ((dia / 2.0 - r) / (angle.to_radians() / 2.0).tan()).min((n.to - n.from) * num!(relative.factor_on_tolerance.model_negative_body));
                profile.extend([[n.from, r + deep * (angle.to_radians() / 2.0).tan()], [n.from + deep, r]]);
            }
            Sink::Step { dia, depth } if detail.sinks && dia / 2.0 > r && depth > 0.0 => profile.extend([[n.from - depth, dia / 2.0], [n.from, dia / 2.0], [n.from, r]]),
            _ => profile.push([n.from, r]),
        }
        profile.push([n.to, r]);
        Some(model::Drill { o: f.o, dir, profile, chamfer: detail.chamfer })
    }

    /// the bodies of the parts that change this one, and which of them could not be had (`lost`); the body is made
    /// again when they changed
    pub fn set_tools(&mut self, tools: Vec<model::Tool>, bores: Vec<Vec<crate::project::Bore>>, names: Vec<String>, lost: Option<String>) {
        self.tool_names = names;
        // (the body of a full file stays as it is there: what its tools are made of is learned beside it)
        let other = tools != self.tools || lost != self.tools_lost || self.made_here && bores != self.bores;
        (self.tools, self.bores, self.tools_lost) = (tools, bores, lost);
        if other {
            let _ = self.rebuild();
        }
    }

    /// the plane the body of this part is built on (its first sketch)
    pub fn base(&self) -> Option<Frame> {
        self.part.as_ref().map(|p| p.base)
    }

    pub fn set_drills(&mut self, drills: Vec<model::Drill>) {
        if drills != self.drills {
            self.drills = drills;
            let _ = self.rebuild();
        }
    }

    fn about(&self) -> String {
        match &self.part {
            Some(p) => format!("body: {}", p.about()),
            None => String::from("no body"),
        }
    }

    /// shows what the last step would give made this way, without writing it down; end it
    /// with a command (extrude, revolve, chamfer) or with cancel_preview
    pub fn preview(&mut self, m: Make) -> Result<(), String> {
        if self.on_file() {
            return Err(self.no_sketch("this"));
        }
        let first = self.at == 0;
        match (m.how, first) {
            (How::Turn, false) if m.screw[1] != 0.0 => return Err(String::from("a helix makes a part of its own for now: it cannot cut into a part or be added to one")),
            (How::Chamfer, true) => return Err(String::from("the cone cut needs a circle sketched on a flat face of the part")),
            (How::Sheet, false) => return Err(String::from("a sheet is the first body of a part for now")),
            _ => {}
        }
        self.apply_chosen_regions();
        let good = self.apply_tried_leans(m.how);
        let s = self.step();
        m.stand.check(m.h)?;
        let was = (s.height, s.op, s.how, s.angle, s.sheet, s.screw, s.anywhere, (s.stand, s.through));
        if self.before_preview.is_none() {
            self.before_preview = Some(was);
        }
        let s = self.step_mut();
        s.through = m.through && !first && m.op == Op::Cut;
        (s.height, s.op, s.how, s.angle, s.sheet, s.screw, s.anywhere, s.stand) = (Some(m.h), if first { Op::New } else { m.op }, m.how, m.angle, m.sheet, if first { m.screw } else { [0.0; 2] }, (m.anywhere || !m.stand.plain()) && !first, m.stand);
        let made = self.rebuild();
        if made.is_err() {
            let s = self.step_mut();
            (s.height, s.op, s.how, s.angle, s.sheet, s.screw, s.anywhere, (s.stand, s.through)) = was;
            s.leans = good;
            let _ = self.rebuild();
        }
        made
    }

    pub fn cancel_preview(&mut self) {
        if let Some((flanges, gap)) = self.before_flanges.take() {
            (self.steps[0].flanges, self.steps[0].gap) = (flanges, gap);
            let _ = self.rebuild();
        }
        self.restore_regions();
        self.restore_leans();
        if let Some(was) = self.before_preview.take() {
            let s = self.step_mut();
            (s.height, s.op, s.how, s.angle, s.sheet, s.screw, s.anywhere, (s.stand, s.through)) = was;
            let _ = self.rebuild();
        }
    }

    /// a line put into the history without running it (tests)
    #[cfg(test)]
    pub fn history_push(&mut self, line: &str) {
        self.history.push(line.to_string());
    }

    /// runs one command; the answer is a line for the person
    pub fn run(&mut self, cmd: &str) -> Result<String, String> {
        self.cancel_preview();
        // the pair form: `extrude height 250` is read as the text the arms below read; what is
        // kept in the history is the pair form with every value written out
        let ctx = crate::pairs::Ctx { height: self.default_height, part: None, selected: vec![], inside: true, fillet_tolerance: None };
        let (canon, defaults, cmd) = match crate::pairs::normalize(cmd, &ctx)? {
            Some(n) => (n.canon, n.defaults, n.pos),
            None => (cmd.split_whitespace().collect::<Vec<_>>().join(" "), vec![], cmd.to_string()),
        };
        let cmd = cmd.as_str();
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let Some(name) = w.first() else { return Err(String::from("empty command")) };
        if *name == "undo" {
            let was = self.clone();
            let mut h = self.history.clone();
            if h.pop().is_none() {
                return Err(String::from("nothing to undo"));
            }
            let first = &self.steps[0];
            let mut fresh = Doc::new(&self.name, first.frame, &first.plane);
            (fresh.quality, fresh.default_height, fresh.free) = (self.quality, self.default_height, self.free);
            fresh.tint = self.tint;
            (fresh.with, fresh.meets) = (self.with.clone(), self.meets);
            *self = fresh;
            for c in h {
                if let Err(e) = self.run(&c) {
                    *self = was;
                    return Err(format!("undo: \"{c}\": {e}. Nothing is changed"));
                }
            }
            return Ok(String::from("undone"));
        }
        // a read part has no first sketch: what draws in one or makes a body of one is refused
        if self.on_file() && !matches!(*name, "material" | "color" | "standard" | "threadform" | "hole" | "sketch" | "edit" | "fillet" | "chamfer" | "deface" | "shiftface") {
            return Err(self.no_sketch(name));
        }
        if self.read.is_some() && *name == "edit" && w.get(1) == Some(&"1") {
            return Err(format!("edit: the first line of this part is not a sketch ({})", self.sketches().0[0]));
        }
        let before = crate::times::of("copy of the part", || self.clone());
        // (words of a part do not make its body again)
        if !matches!(*name, "material" | "color" | "standard" | "threadform") {
            self.take_script();
        }
        // regions named by ids are kept as points inside them, outlines by a line of them (doc_regions.rs)
        let canon = self.takes_form(&canon, true)?.0;
        match self.apply(name, &w[1..]) {
            Ok(m) => {
                // a threaded part whose body was changed is no fastener for the STL file any more:
                // the mesh with the real thread knows nothing of the change
                let volume = |d: &Doc| d.part.as_ref().map(|p| p.volume);
                if self.print.is_some() && volume(&before) != volume(self) {
                    self.print = None;
                }
                // a warning about a fillet is said when it comes, not with every later line
                let known = before.fillet_care();
                let m = self.fillet_care().into_iter().filter(|w| !known.contains(w)).fold(m, |m, w| format!("{m}; {w}"));
                self.history.push(canon);
                // (a hole by numbers whose body was changed by hand is an ordinary body from here on)
                let m = self.no_bore(&before, m);
                Ok(match defaults.is_empty() {
                    true => m,
                    false => format!("{m} (by default: {})", defaults.join(", ")),
                })
            }
            Err(e) => {
                *self = before;
                Err(e)
            }
        }
    }

    fn no_sketch(&self, name: &str) -> String {
        if self.gear.is_some() {
            return format!("{name} needs a sketch, and no sketch of {0} is open (it is a gear: gears.change row \"{0}\" ... changes its numbers): sketch on its flat faces (sketch cut on 1 face top)", self.name);
        }
        if self.vase.is_some() {
            return format!("{name} needs a sketch, and no sketch of {0} is open (it is a vase: vase.change row \"{0}\" ... changes its numbers): sketch on its flat top or foot (sketch cut on 1 face top)", self.name);
        }
        format!("{name} needs a sketch, and no sketch of {} is open (its body {}): sketch on a flat face of it (double click the face), or draw in a part of its own (part)", self.name, if self.read.as_ref().is_some_and(|r| r.file.starts_with("loft ")) { "is a loft" } else if self.read.as_ref().is_some_and(|r| r.file.starts_with("sweep ")) { "is a sweep" } else { "was read from a STEP file" })
    }

    fn apply(&mut self, name: &str, args: &[&str]) -> Result<String, String> {
        match name {
            "extrude" => {
                let h = nums(&args[..args.len().min(1)])?;
                let (mut op, mut angle, mut twist, mut i) = (None, 0.0, 0.0, 1);
                let (mut anywhere, mut through) = (false, false);
                let mut stand = Stand::default();
                let mut take = None;
                let mut leans = vec![];
                while i < args.len() {
                    if LEANS.contains(&args[i]) {
                        let (l, n) = read_leans(&args[i..])?;
                        leans = l;
                        i += n;
                    } else if args[i] == "angle" {
                        angle = *nums(&args[(i + 1).min(args.len())..(i + 2).min(args.len())])?.first().ok_or("angle needs degrees")?;
                        i += 2;
                    } else if args[i] == "twist" {
                        twist = *nums(&args[(i + 1).min(args.len())..(i + 2).min(args.len())])?.first().ok_or("twist needs degrees")?;
                        i += 2;
                    } else if TAKES.contains(&args[i]) {
                        let (t, n) = read_takes(&args[i..])?;
                        take = Some(t);
                        i += n;
                    } else if STANDS.contains(&args[i]) {
                        let (s, n) = Stand::read(&args[i..])?;
                        stand = s;
                        i += n;
                    } else if args[i] == ANYWHERE {
                        anywhere = true;
                        i += 1;
                    } else if args[i] == THROUGH {
                        through = true;
                        i += 1;
                    } else {
                        op = Some(Op::read(args[i]).ok_or(format!("extrude: new, add, cut, angle <degrees> or twist <degrees>, not {}", args[i]))?);
                        i += 1;
                    }
                }
                let first = self.at == 0;
                if twist != 0.0 && !first {
                    return Err(String::from("a twisted extrude makes the first body of a part for now"));
                }
                if twist != 0.0 && angle != 0.0 {
                    return Err(String::from("twist and draft angle together are not there yet: one of them"));
                }
                if twist != 0.0 && !leans.is_empty() {
                    return Err(String::from("twist and sides with a lean of their own together are not there: one of them"));
                }
                if anywhere && first {
                    return Err(format!("extrude: {ANYWHERE} is for a sketch that changes a part that is there: the first body of a part goes along its sketch anyway"));
                }
                let height = *h.first().ok_or("extrude needs a height")?;
                stand.check(height).map_err(|e| format!("extrude: {e}"))?;
                if through && (first || op.unwrap_or(self.step().op) != Op::Cut) {
                    return Err(format!("extrude: {THROUGH} is for a cut: it goes right through the part, whatever that becomes. A pull that adds has a height"));
                }
                if let Some(l) = leans.iter().find(|l| through && l.reach) {
                    return Err(format!("extrude: {} is how far a side has gone at the full height, and a cut with {THROUGH} has none that stays: give its lean in degrees (lean_line, lean_circle)", l.words()));
                }
                if through && stand.two_sided() && (angle != 0.0 || !leans.is_empty()) {
                    return Err(format!("extrude: walls that lean begin at one end of the cut, and a cut with {THROUGH} to both sides has no end that stays: one side only, or without the lean"));
                }
                let gone = self.take_leans(leans)?;
                let s = self.step_mut();
                (s.height, s.stand, s.through) = (Some(height), stand, through);
                s.anywhere = anywhere || (!stand.plain() && !first);
                s.op = if first { Op::New } else { op.unwrap_or(s.op) };
                (s.how, s.angle, s.sheet, s.screw) = (How::Pull, angle, None, [twist, 0.0]);
                if first && op.is_some_and(|o| o != Op::New) {
                    return Err(String::from("this sketch lies on no face: it makes a part of its own; add and cut need a sketch on a face of a part (sketch add on 1 face top)"));
                }
                self.named_regions(&take, "extrude")?;
                self.take_regions(take, "extrude")?;
                self.rebuild()?;
                Ok(format!("{}{}{}", self.about(), self.closed_words(), gone.map_or(String::new(), |g| format!("; {g}"))))
            }
            "sheet" => {
                // sheet <thickness> <inside radius> <k> [length <mm>] [flip]
                let v = nums(&args[..args.len().min(3)])?;
                if v.len() != 3 {
                    return Err(String::from("sheet needs thickness, inside bend radius and k factor"));
                }
                if !(v[2] > 0.0 && v[2] <= 1.0) {
                    return Err(format!("the k factor is the place of the fibre that keeps its length, as a part of the thickness: above 0, at most 1 (0.5 = the middle), not {}", v[2]));
                }
                let (mut length, mut flip, mut i) = (None, false, 3);
                let mut sheet_take = None;
                let mut tray = [0.0; 2];
                // plate / profile: what the operation (sheet.plate, sheet.profile) expects
                let mut expect = "";
                while i < args.len() {
                    match args[i] {
                        "flip" => i += 1,
                        word if TAKES.contains(&word) => {
                            let (t, n) = read_takes(&args[i..])?;
                            sheet_take = Some(t);
                            i += n;
                            continue;
                        }
                        "plate" | "profile" => {
                            expect = args[i];
                            i += 1;
                            continue;
                        }
                        "tray" => {
                            let wd = nums(&args[(i + 1).min(args.len())..(i + 3).min(args.len())])?;
                            if wd.len() != 2 || wd[0] <= 0.0 || wd[1] <= 0.0 {
                                return Err(String::from("tray needs the width and the depth of the floor rectangle in mm"));
                            }
                            tray = [wd[0], wd[1]];
                            i += 3;
                            continue;
                        }
                        "length" => {
                            length = Some(*nums(&args[(i + 1).min(args.len())..(i + 2).min(args.len())])?.first().ok_or("length needs mm")?);
                            i += 2;
                            continue;
                        }
                        other => return Err(format!("sheet: length <mm>, tray <width> <depth> or flip, not {other}")),
                    }
                    flip = true;
                }
                if self.at != 0 {
                    return Err(String::from("a sheet is the first body of a part for now"));
                }
                let profile = self.step().profile().is_some();
                if expect == "plate" && profile {
                    return Err(String::from("sheet.plate makes a flat sheet from a closed outline, but the open sketch is an open chain of lines: use sheet.profile"));
                }
                if expect == "profile" && !profile {
                    return Err(String::from("sheet.profile makes a bent sheet from an open chain of lines, but the open sketch is a closed outline: use sheet.plate"));
                }
                let default = self.default_height;
                let s = self.step_mut();
                // a flat sheet is as high as it is thick; a profile is pulled to its length
                let h = if profile { length.or(s.height.filter(|_| s.how == How::Sheet)).unwrap_or(default) } else { v[0] };
                if tray[0] > 0.0 && !profile {
                    return Err(String::from("a tray needs an open chain of lines: the cross-section of its side, starting on the floor"));
                }
                s.screw = tray;
                (s.height, s.op, s.how, s.angle, s.sheet) = (Some(h), Op::New, How::Sheet, 0.0, Some(Sheet { t: v[0], r: v[1], k: v[2], flip }));
                if sheet_take.is_some() && profile {
                    return Err(String::from("regions: a bent sheet is made of an open chain of lines, which bounds no region; regions are for sheet.plate"));
                }
                self.take_regions(sheet_take, "sheet.plate")?;
                self.rebuild()?;
                Ok(match self.part.as_ref().and_then(|p| p.flat.as_ref()) {
                    Some(f) => format!("{}; flat: {} x {} mm, {} bends", self.about(), short(f.width), short(f.length), f.bends.len()),
                    None => self.about(),
                })
            }
            "tray" => {
                // tray <width> <depth> <thickness> <inside radius> <k> <angle> <length> [<angle> <length> ...]
                // a box folded from one sheet: the floor rectangle (the sharp corner lines of
                // its lower face), then for all four sides the same bends: up by the angle
                // (90 = upright wall, less = leaning outward), a straight piece of that
                // length, then maybe a rim bent back outward by the next angle, and so on
                let v = nums(args)?;
                if v.len() < 7 || v.len() % 2 == 0 {
                    return Err(String::from("tray needs: width depth thickness inside_radius k, then angle and length for each bend: tray 200 120 4 10 0.4 90 50   (a rim bent outward: ... 90 50 90 15)"));
                }
                if self.at != 0 {
                    return Err(String::from("a tray is the first body of a part for now"));
                }
                let (w, dp, t, r) = (v[0], v[1], v[2], v[3]);
                let first = v[5];
                if !(first > 0.0 && first < 180.0) {
                    return Err(String::from("the first bend angle must lie between 0 and 180 degrees"));
                }
                // the floor strip of the section: past the start of the bend, with some room
                let inward = (r + t) * (first.to_radians() / 2.0).tan() + t.max(2.0);
                if inward >= w.min(dp) / 2.0 {
                    return Err(format!("the floor is too small for this bend: it needs more than {} mm in both directions", short(2.0 * inward)));
                }
                let mut chain = format!("chain points {} 0 0 0", -inward);
                let (mut at, mut heading) = ([0.0f64, 0.0], 0.0f64);
                for b in v[5..].chunks(2) {
                    // the first bend goes up, every later one back outward
                    heading += if heading == 0.0 { b[0] } else { -b[0] };
                    at = [at[0] + b[1] * heading.to_radians().cos(), at[1] + b[1] * heading.to_radians().sin()];
                    chain += &format!(" {} {}", at[0], at[1]);
                }
                let old = self.step().clone();
                *self.step_mut() = Step::new(old.frame, &old.plane, old.op);
                let made = self.run(&chain).and_then(|_| self.run(&format!("sheet.profile thickness {t} radius {r} k {} tray {w} {dp}", v[4])));
                if made.is_err() {
                    *self.step_mut() = old;
                    let _ = self.rebuild();
                }
                made.map(|m| format!("tray {} x {}: {m}", short(w), short(dp)))
            }
            "thread" => {
                // thread <circle> <diameter> <pitch> [length]   or   thread <circle> off
                let circle = args.first().and_then(|s| s.parse::<usize>().ok()).filter(|c| self.step().circle_there(*c)).ok_or("fasteners.thread needs the number of a circle of the open sketch")?;
                if args.get(1) == Some(&"off") {
                    self.step_mut().threads.retain(|t| t.0 != circle);
                    return Ok(String::from("thread tag removed"));
                }
                let v = nums(&args[1..args.len().min(4)])?;
                if v.len() < 2 || v.iter().any(|x| *x <= 0.0) {
                    return Err(String::from("fasteners.thread needs the circle, the nominal diameter and the pitch (and a length when not all of it is threaded)"));
                }
                if self.round(self.at, circle).is_none() {
                    return Err(String::from("a thread tag needs a circle that was pulled straight to a cylinder or cut as a hole"));
                }
                let s = self.step_mut();
                s.threads.retain(|t| t.0 != circle);
                s.threads.push((circle, v[0], v[1], v.get(2).copied()));
                Ok(format!("thread tag M{} x {}: a note on the {}; the body stays smooth", short(v[0]), short(v[1]), if self.round(self.at, circle).is_some_and(|r| r.4) { "hole" } else { "cylinder" }))
            }
            "revolve" => {
                let first = self.at == 0;
                let (op, args) = match args {
                    ["add", rest @ ..] => (Op::Add, rest),
                    ["cut", rest @ ..] => (Op::Cut, rest),
                    // (a sketch on a face says itself what is done with it)
                    _ if !first => (if self.step().op == Op::Cut { Op::Cut } else { Op::Add }, args),
                    _ => (Op::New, args),
                };
                if first && op != Op::New {
                    return Err(String::from("revolve add and cut change a part that has a body; this is its first one: revolve"));
                }
                let take = match args {
                    [] => None,
                    [word, ..] if TAKES.contains(word) => match read_takes(args)? {
                        (t, n) if n == args.len() => Some(t),
                        _ => return Err(String::from("revolve: nothing, or what it takes: regions <ids>, regions at <x> <y>, outline <n>, run <lines> (revolve regions 2)")),
                    },
                    _ => return Err(String::from("revolve: nothing, or what it takes: regions <ids>, regions at <x> <y>, outline <n>, run <lines> (revolve regions 2)")),
                };
                let s = self.step_mut();
                (s.height, s.op, s.how, s.angle, s.screw) = (Some(0.0), op, How::Turn, 0.0, [0.0; 2]);
                self.named_regions(&take, "revolve")?;
                self.take_regions(take, "revolve")?;
                self.rebuild()?;
                Ok(self.about())
            }
            "hole" => {
                // hole <diameter> <from> <to> [cone <diameter> <angle> | step <diameter> <depth>] | hole off
                if args == ["off"] {
                    self.negative = None;
                    return Ok(String::from("no negative body"));
                }
                let v = nums(&args[..args.len().min(3)])?;
                if v.len() != 3 || v[0] <= 0.0 || v[1] >= v[2] {
                    return Err(String::from("hole needs a diameter above 0 and from < to (mm along the axis of the part, through the origin of its first outline); then maybe: cone <diameter> <angle> or step <diameter> <depth>; or: hole off"));
                }
                let sink = match args.get(3).copied() {
                    None => Sink::None,
                    Some(kind @ ("cone" | "step")) => {
                        let w = nums(&args[4..])?;
                        if w.len() != 2 || w[0] <= v[0] || w[1] <= 0.0 {
                            return Err(format!("{kind} needs a diameter above that of the hole and {}", if kind == "cone" { "the whole angle of the cone in degrees" } else { "a depth in mm" }));
                        }
                        if kind == "cone" { Sink::Cone { dia: w[0], angle: w[1] } } else { Sink::Step { dia: w[0], depth: w[1] } }
                    }
                    Some(other) => return Err(format!("hole: cone or step, not {other}")),
                };
                self.negative = Some(Negative { dia: v[0], from: v[1], to: v[2], sink });
                Ok(format!("negative body: a hole D{} from {} to {} mm along the axis of the part{}; it is cut out of the other parts", short(v[0]), short(v[1]), short(v[2]), match sink {
                    Sink::None => String::new(),
                    Sink::Cone { dia, angle } => format!(", with a countersink D{} of {} degrees", short(dia), short(angle)),
                    Sink::Step { dia, depth } => format!(", with a counterbore D{} x {}", short(dia), short(depth)),
                }))
            }
            // flange <side> <angle> height <mm> | length <mm> [rim <mm>]   bends one side of
            // the flat sheet up; flange <side> off; sheet.flange gap <mm>
            "flange" | "sheet.flange" => {
                let s0 = &self.steps[0];
                if s0.how != How::Sheet || s0.height.is_none() || s0.profile().is_some() {
                    return Err(String::from("flange bends a side of a flat sheet: make the sheet from a closed outline first (Sheet)"));
                }
                // name=value is the same as name value (angle=60 height=250)
                let paired: Vec<String> = args.iter().flat_map(|a| match a.split_once('=') {
                    Some((k, v)) if !k.is_empty() => std::iter::once(k.to_string()).chain(Some(v.to_string()).filter(|v| !v.is_empty())).collect::<Vec<_>>(),
                    _ => vec![a.to_string()],
                }).collect();
                let paired: Vec<&str> = paired.iter().map(String::as_str).collect();
                // the plain word `flange` and the old positional form are gone: say how the line reads now
                let numeric_first = paired.first().filter(|f| f.split(',').all(|x| x.parse::<usize>().is_ok()));
                if name == "flange" || numeric_first.is_some() {
                    let body = match numeric_first {
                        Some(first) => {
                            let rest = &paired[1..];
                            let (angle, rest) = match rest.first().filter(|x| x.replace(',', ".").parse::<f64>().is_ok()) {
                                Some(a) => (format!(" angle {a}"), &rest[1..]),
                                None => (String::new(), rest),
                            };
                            format!("sides {first}{angle}{}{}", if rest.is_empty() { "" } else { " " }, rest.join(" "))
                        }
                        None => paired.join(" "),
                    };
                    return Err(format!("this line is in the old form: sheet.flange {body}"));
                }
                return self.flange_words(&paired);
            }
            // clashes [mm]: the parts of a flanged sheet that are nearer to each other than
            // the distance (0.5 when none is given), nearest first
            "clashes" => {
                let s = &self.steps[0];
                let (Some(sh), false) = (s.sheet.filter(|_| s.how == How::Sheet), s.flanges.is_empty()) else {
                    return Err(String::from("clashes looks at a flat sheet with flanges"));
                };
                let near = match args.first() {
                    Some(x) => x.replace(',', ".").parse::<f64>().ok().filter(|x| x.is_finite() && *x >= 0.0).ok_or("clashes: the distance in mm")?,
                    None => 0.5,
                };
                let Some(base) = &s.plate_base() else {
                    return Err(String::from("the plate has no outline of straight lines"));
                };
                let flanges = crate::addons::sheet::flange::plan(base, sh.t, sh.r, s.gap, &s.flanges)?;
                let found = cadaster_kernel::folded_clashes(base, sh.t, &flanges, near).map_err(|e| format!("the kernel refused: {e:?}"))?;
                let name = |p: &cadaster_kernel::SheetPart| {
                    let piece = match p.path.len() {
                        0 => String::from("plate"),
                        1 => format!("wall of side {}", flanges[p.path[0]].side),
                        _ => format!("rim of side {}", flanges[p.path[0]].side),
                    };
                    if p.bend { format!("bend to the {piece}") } else { piece }
                };
                if found.is_empty() {
                    return Ok(format!("no two parts of the sheet are nearer than {} mm", short(near)));
                }
                // a sheet on the other side of its plane: its points lie below the sketch
                let way = if sh.flip { -1.0 } else { 1.0 };
                let lines: Vec<String> = found.iter().map(|c| format!("{} - {}: {}{:.6} mm at {:.2} {:.2} {:.2}", name(&c.first), name(&c.second), if c.overlap { "RUN INTO EACH OTHER, " } else { "" }, c.distance, c.at[0][0], c.at[0][1] * way, c.at[0][2] * way)).collect();
                return Ok(format!("{} pair(s) nearer than {} mm (points in the coordinates of the plate):\n{}", found.len(), short(near), lines.join("\n")));
            }
            "mark" => {
                // mark <x> <y> <name> | mark <name> off: a named point of the open sketch
                if args.len() == 2 && args[1] == "off" {
                    let before = self.step().marks.len();
                    self.step_mut().marks.retain(|m| m.0 != args[0]);
                    return if self.step().marks.len() < before { Ok(format!("mark {} removed", args[0])) } else { Err(format!("the open sketch has no mark {}", args[0])) };
                }
                let v = nums(&args[..args.len().min(2)])?;
                let name = args.get(2..).map(|r| r.join(" ")).unwrap_or_default();
                if v.len() != 2 || name.is_empty() {
                    return Err(String::from("mark needs x, y and a name: mark 15 20 A   (mark A off removes it)"));
                }
                if self.mark(&name).is_some() && !self.step().marks.iter().any(|m| m.0 == name) {
                    return Err(format!("another sketch of this part has a mark {name} already"));
                }
                self.step_mut().marks.retain(|m| m.0 != name);
                self.step_mut().marks.push((name.clone(), [v[0], v[1]]));
                Ok(format!("mark {name} at {} {}: rows can be fixed to it (fix) and parts joined by it (join)", short(v[0]), short(v[1])))
            }
            "threadform" => {
                // threadform <angle>: the thread of this fastener when it is printed
                let v = nums(args)?;
                if v.len() != 1 || !(20.0..=120.0).contains(&v[0]) {
                    return Err(String::from("fasteners.threadform needs the angle between the flanks, 20 to 120 degrees (60 is the metric thread, 90 prints without supports)"));
                }
                self.thread_angle = v[0];
                Ok(format!("thread form for printing: flanks at {} degrees{}", short(v[0]), if self.print.is_none() { " (this part is not a threaded standard part: nothing changes)" } else { "" }))
            }
            "standard" => {
                self.standard = (args != ["off"] && !args.is_empty()).then(|| args.join(" "));
                Ok(match &self.standard {
                    Some(s) => format!("standard part: {s}; negative bodies of other parts do not cut it"),
                    None => String::from("not a standard part"),
                })
            }
            "helix" => {
                // helix <pitch> <turns>: the outline climbs the axis while it goes round it
                let v = nums(&args[..args.len().min(2)])?;
                if v.len() != 2 || args.len() != 2 {
                    return Err(String::from("helix needs the pitch in mm (below 0: goes down, a left-hand screw) and the number of turns"));
                }
                if self.at != 0 {
                    return Err(String::from("helix makes the first body of a part for now"));
                }
                let s = self.step_mut();
                (s.height, s.op, s.how, s.angle, s.screw) = (Some(0.0), Op::New, How::Turn, 0.0, [v[0], v[1]]);
                self.rebuild()?;
                Ok(self.about())
            }
            "chamfer" => self.chamfer_words(args),
            "conecut" => {
                let a = nums(&args[..args.len().min(1)])?.first().copied().unwrap_or(30.0);
                if self.at == 0 {
                    return Err(String::from("the cone cut needs a circle sketched on a flat face of the part"));
                }
                let s = self.step_mut();
                (s.height, s.op, s.how, s.angle) = (Some(0.0), Op::Cut, How::Chamfer, a);
                self.rebuild()?;
                Ok(self.about())
            }
            "edit" => {
                let n = args.first().and_then(|s| s.parse::<usize>().ok()).filter(|n| *n >= 1 && *n <= self.steps.len()).ok_or(format!("edit needs the number of a sketch, 1 to {}", self.steps.len()))?;
                if self.steps[n - 1].fillet.is_some() {
                    return Err(format!("step {n} is a fillet: its numbers are changed with fillet change step {n} radius <mm> (or edge <id> ...), fillet remove step {n} takes it away"));
                }
                if self.steps[n - 1].bevel.is_some() {
                    return Err(format!("step {n} is a chamfer: its numbers are changed with chamfer change step {n} size <mm> (or edge <id> ...), chamfer remove step {n} takes it away"));
                }
                if self.steps[n - 1].gone.is_some() {
                    return Err(format!("step {n} deletes faces: it has no numbers to change (undo takes it back)"));
                }
                if self.steps[n - 1].shift.is_some() {
                    return Err(format!("step {n} moves faces: move them once more, or take it back with undo"));
                }
                if self.steps[n - 1].joined.is_some() {
                    return Err(format!("step {n} is an applied cut, fuse or common: it has no numbers to change. Delete its faces (select them, Delete), or take it back with undo"));
                }
                self.at = n - 1;
                Ok(format!("step {n} of the history is chosen: with no sketch open a pull changes its numbers"))
            }
            "fillet" => self.fillet_words(args),
            "deface" => self.delete_words(args),
            "movepiece" => self.move_pieces(args),
            "mirrorpiece" => self.mirror_pieces(args),
            "roundcorner" => self.round_corner(args),
            "delpiece" => self.delete_pieces(args),   "delsize" => self.delete_sizes(args),
            "touchline" => self.touch_line(args),
            "shiftface" => self.move_words(args),
            "clear" => {
                let old = self.step().clone();
                *self.step_mut() = Step::new(old.frame, &old.plane, old.op);
                self.step_mut().on = old.on;
                // the counters of the ids go on: a number is never given twice
                self.step_mut().regions = old.regions.cleared();
                self.sketch_changed(old.height.is_some())?;
                Ok(String::from("empty sketch"))
            }
            "sketch" => {
                // sketch add|cut on <sketch number> top|floor|bottom   (follows that sketch)
                // sketch add|cut <12 numbers: origin, U, V, N>          (a fixed plane)
                let op = args.first().and_then(|s| Op::read(s)).filter(|o| *o != Op::New).ok_or("sketch needs add or cut")?;
                if self.part.is_none() {
                    return Err(String::from("the part has no body yet: pull a sketch first"));
                }
                let said = if op == Op::Add { "add" } else { "cut" };
                if args.get(1) == Some(&"on") {
                    let k = args.get(2).and_then(|s| s.parse::<usize>().ok()).filter(|k| *k >= 1 && *k <= self.steps.len()).ok_or(format!("sketch on: the number of a sketch, 1 to {}", self.steps.len()))?;
                    let role = match args.get(3).copied() {
                        Some("top") | Some("floor") => Role::End,
                        Some("bottom") => Role::Start,
                        _ => return Err(String::from("sketch on <number> needs top, floor or bottom")),
                    };
                    let frame = self.face(k - 1, role).ok_or(format!("sketch {k} has no such flat face"))?;
                    let mut step = Step::new(frame, "a face", op);
                    step.on = Some((k - 1, role));
                    step.regions.border = Some(self.border_in(&frame));
                    step.refresh_regions()?;
                    self.steps.push(step);
                    self.at = self.steps.len() - 1;
                    return Ok(format!("new sketch on the {} of sketch {k}: it will {said} material and follows that sketch", role.word(self.steps[k - 1].op)));
                }
                let v = nums(&args[1..args.len().min(13)])?;
                if v.len() != 12 {
                    return Err(String::from("sketch needs on <number> top|floor|bottom, or 12 numbers: origin, U, V, N"));
                }
                let frame = Frame { o: [v[0], v[1], v[2]], u: [v[3], v[4], v[5]], v: [v[6], v[7], v[8]], n: [v[9], v[10], v[11]] };
                let mut step = Step::new(frame, "a face", op);
                step.regions.border = Some(self.border_in(&frame));
                step.refresh_regions()?;
                self.steps.push(step);
                self.at = self.steps.len() - 1;
                Ok(format!("new sketch on a face: it will {said} material"))
            }
            // auxline|auxcircle <numbers, "1,2,5" or "1-3"> on|off: the flag of lines and circles
            "auxline" | "auxcircle" => {
                let state = match args.last().copied() {
                    Some("on") => 1,
                    Some("off") => 0,
                    Some("centre") => 2,
                    _ => return Err(format!("{name}: the numbers, then on, off or center")),
                };
                let said = self.step_mut().set_aux(&name[3..], &args[..args.len() - 1].join(" "), state)?;
                if self.steps.iter().any(|s| s.height.is_some()) {
                    self.sketch_changed(self.step().height.is_some())?;
                    return Ok(format!("{said}; {}", self.about()));
                }
                Ok(said)
            }
            // the line of older files that takes a helper line away, and the words for one that is there (doc_helpers.rs)
            "auxhelper" => self.old_helper_off(args),
            "auxset" => self.set_helper(args),
            _ => {
                // a trailing `aux` makes the drawn thing auxiliary
                let (args, flag) = match args.split_last() {
                    Some((&"aux", rest)) if name != "aux" => (rest, 1u8),
                    Some((&"centre", rest)) => (rest, 2u8),
                    _ => (args, 0u8),
                };
                self.step_mut().next_aux = flag;
                let said = self.step_mut().apply(name, &nums(args)?);
                self.step_mut().next_aux = 0;
                let said = said?;
                if self.steps.iter().any(|s| s.height.is_some()) {
                    self.sketch_changed(self.step().height.is_some())?;
                    return Ok(format!("{said}; {}", self.about()));
                }
                Ok(said)
            }
        }
    }
}


// ---------------------------------------------------------------- the inner form (inner.rs): what a .cdg file keeps of a part

impl Doc {
    pub(crate) fn taken_outlines(&mut self) -> Vec<Outline> {
        self.taken()
    }

    /// the step that is changed now is a cut that goes right through
    pub(crate) fn pulls_through(&self) -> bool {
        self.step().through
    }

    /// the step that is changed now is a pull with the word `anywhere`
    pub(crate) fn pulls_anywhere(&self) -> bool {
        self.step().anywhere
    }
}

inner_enum!(Closed { 0 Path(p), 1 Circle(n), 2 Open(p) });
inner_fields!(OnFace { part, op, on });
inner_fields!(Step { frame, on, threads, plane, op, height, how, angle, leans, screw, sheet, sk, lines, bulge, circles, closed, aux, aux_lines, aux_circles, marks, flanges, gap, len_rule, dia_rule, freedom, regions, fillet, bevel, gone ; next_aux, leans_was, leans_tried } + { shift = None, anywhere = false, joined = None, curve = vec![], stand = Stand::default(), through = false, seen = None }
    was { frame, on, threads, plane, op, height, how, angle, leans, screw, sheet, sk, lines, bulge, circles, closed, aux, aux_lines, aux_circles, marks, flanges, gap, len_rule, dia_rule, freedom, regions, fillet, bevel ; gone, shift, anywhere, joined, curve, stand, through, seen, next_aux, leans_was, leans_tried }
    was { frame, on, threads, plane, op, height, how, angle, screw, sheet, sk, lines, bulge, circles, closed, aux, aux_lines, aux_circles, marks, flanges, gap, len_rule, dia_rule, freedom, regions, fillet, bevel ; leans, gone, shift, anywhere, joined, curve, stand, through, seen, next_aux, leans_was, leans_tried });
inner_fields!(Doc { name, quality, default_height, part, steps, at, history, standard, library, made_from, bar, negative, body, model, norm, tint, free, face, thread_angle, flange_default, print, drills, mirror, combined, tools, tool_names, tools_lost, drill_problem, pieces, read, vase, gear, missing, built_as ; before_preview, before_flanges, with, meets, joined, made_here } + { bores = vec![], bore = None });

impl Doc {
    /// a part that was read from a file: do its numbers name only what is there (else drawing it would stop the program)
    /// a gear with teeth whose blank is not there (it came out of a full file, which does not hold it)
    fn gear_without_blank(&self) -> bool {
        self.gear.as_ref().is_some_and(|g| !g.off) && !self.read.as_ref().is_some_and(|r| r.gear.is_some())
    }

    /// after a full file was read: a gear gets the blank under its teeth, made from its numbers (some milliseconds; the teeth are in the file)
    pub(crate) fn give_blank(&mut self) -> Result<(), String> {
        if let (true, Some(k), Some(r)) = (self.gear_without_blank(), &self.gear, &self.read) {
            self.read = Some(crate::stepin::ReadPart::with_blank(r, crate::addons::gears::core_of(k)?));
        }
        Ok(())
    }

    pub(crate) fn sound(&self) -> bool {
        let step = |s: &Step| {
            let (xy, radii, _) = s.sk.numbers();
            let point = |p: usize| p < xy.len() / 2;
            let (l, c) = (s.lines.len(), s.circles.len());
            s.lines.iter().flatten().all(|p| point(*p))
                && s.circles.iter().all(|x| point(x.0) && x.1 < radii.len())
                && s.closed.iter().all(|x| match x {
                    Closed::Path(p) | Closed::Open(p) => p.iter().all(|p| point(*p)),
                    Closed::Circle(n) => *n < c,
                })
                && [s.bulge.len(), s.aux_lines.len(), s.len_rule.len()] == [l; 3]
                && [s.aux_circles.len(), s.dia_rule.len()] == [c; 2]
                && s.threads.iter().all(|t| t.0 < c)
        };
        // (a gear needs the blank under its teeth: `give_blank`)
        let gear = !self.gear_without_blank();
        gear && self.at < self.steps.len() && self.steps.iter().all(step) && self.part.iter().flat_map(|p| &p.rounds).all(|r| r.step < self.steps.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(d: &mut Doc, lines: &[&str]) {
        lines.iter().for_each(|l| {
            d.run(l).unwrap_or_else(|e| panic!("{l}: {e}"));
        });
    }

    /// how often the lines made the body again
    fn rebuilds(d: &mut Doc, lines: &[&str]) -> usize {
        let before = REBUILDS.with(|n| n.get());
        run(d, lines);
        REBUILDS.with(|n| n.get()) - before
    }

    /// everything of the body
    fn body(d: &Doc) -> String {
        let p = d.part.as_ref().unwrap();
        format!("{:?} {:?} {:?} {:?} {:?} {}", p.volume, p.solid, p.points, p.triangles, p.edges, p.step)
    }

    /// the body is the one its steps make now
    fn is_current(d: &Doc) {
        let mut again = d.clone();
        again.rebuild().unwrap();
        assert_eq!(body(d), body(&again));
    }

    const TOP: &str = "sketch add origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1";
    const DRAWN: [&str; 8] = ["rect from 5 5 to 12 12", "circle at 20 10 radius 3", "line from 0 0 to 5 1", "aux line 4", "aux line 4 off", "dia circle 0 diameter 8", "clear", "circle at 30 10 radius 4"];

    fn plate() -> Doc {
        let mut d = Doc::new("plate", model::WORLD, "XY");
        run(&mut d, &["rect from 0 0 to 40 20", "extrude height 10"]);
        d
    }

    #[test]
    fn drawing_in_a_sketch_no_step_uses_does_not_make_the_body_again() {
        // on a fixed plane, and on a face of the first sketch
        for start in [TOP, "sketch add on 1 face top"] {
            let mut d = plate();
            let before = body(&d);
            assert_eq!(rebuilds(&mut d, &[start]), 0);
            assert_eq!(rebuilds(&mut d, &DRAWN), 0);
            assert_eq!(body(&d), before);
            is_current(&d);
            // and the drawn circle is there when it is pulled
            assert_eq!(rebuilds(&mut d, &["extrude height 5 add"]), 1);
            let want = 8000.0 + std::f64::consts::PI * 16.0 * 5.0;
            assert!((d.part.as_ref().unwrap().volume - want).abs() < 1e-6);
            // from now on it is used
            assert_eq!(rebuilds(&mut d, &["dia circle 0 diameter 6"]), 1);
            is_current(&d);
        }
    }

    #[test]
    fn a_changed_sketch_that_a_step_uses_changes_the_body() {
        let vol = |d: &Doc| d.part.as_ref().unwrap().volume;
        let pi = std::f64::consts::PI;
        // extrude, with an unused sketch behind it: edit goes back to the used one
        let mut d = plate();
        run(&mut d, &[TOP, "circle at 20 10 radius 3", "edit sketch 1"]);
        assert_eq!(rebuilds(&mut d, &["circle at 10 10 radius 2"]), 1);
        assert!((vol(&d) - (8000.0 - pi * 40.0)).abs() < 1e-6, "{}", vol(&d));
        is_current(&d);
        // a cut on the face of a pulled sketch, whose sketches are then both changed
        let mut d = plate();
        run(&mut d, &["sketch cut on 1 face top", "circle at 20 10 radius 3", "extrude height 4 cut", "dia circle 0 diameter 8"]);
        assert!((vol(&d) - (8000.0 - pi * 64.0)).abs() < 1e-6, "{}", vol(&d));
        is_current(&d);
        run(&mut d, &["edit sketch 1", "circle at 5 5 radius 1"]);
        assert!((vol(&d) - (8000.0 - pi * 74.0)).abs() < 1e-6, "{}", vol(&d));
        is_current(&d);
        // chosen regions
        let mut d = Doc::new("two", model::WORLD, "XY");
        run(&mut d, &["rect from 0 0 to 10 10", "circle at 30 5 radius 4", "extrude height 2 regions at 5 5"]);
        assert!((vol(&d) - 200.0).abs() < 1e-6);
        run(&mut d, &["circle at 5 5 radius 1"]);
        is_current(&d);
        // turned, and a flat sheet
        for make in ["revolve", "sheet.plate thickness 2 radius 3 k 0.4"] {
            let mut d = Doc::new("other", model::WORLD, "XY");
            run(&mut d, &["rect from 20 0 to 60 30", make]);
            let was = vol(&d);
            assert_eq!(rebuilds(&mut d, &["len line 0 length 50"]), 1, "{make}");
            assert!((vol(&d) - was).abs() > 100.0, "{make}: {} of {was}", vol(&d));
            is_current(&d);
        }
    }

    #[test]
    fn a_body_that_is_not_current_is_made_again_by_the_next_line() {
        // the STEP text of the body holds the name of the part
        let mut d = plate();
        run(&mut d, &[TOP]);
        d.name = String::from("renamed");
        assert_eq!(rebuilds(&mut d, &["circle at 20 10 radius 3", "circle at 30 10 radius 3"]), 1);
        is_current(&d);
        // the last try failed
        d.built_as = None;
        assert_eq!(rebuilds(&mut d, &["circle at 10 10 radius 3"]), 1);
    }
}
