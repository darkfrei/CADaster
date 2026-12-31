// the project: a tree of three kinds of objects: assembly, part, sketch. They are independent:
// each is moved, hidden and deleted by itself, and nothing is hidden by the program. An assembly
// holds assemblies, parts and sketches; a part may hold sketches (its folder "Sketches"); all of
// them may lie at the root. A sketch IS its plane: there are no rows for planes. A part keeps
// how it was made (its history, doc.rs) as a frozen copy of the outlines: changing, moving or
// deleting a sketch never changes a part. Commands of its own (the texts the arms below read;
// pairs.rs makes them of the name value pairs a person writes):
//   sketch xy|xz|yz | sketch plane <12 numbers: origin, U, V, N> (a sketch at the root, open)
//   sketch add|cut on <step> top|floor|bottom | sketch add|cut <12 numbers> (on a face of the
//   active part, in its coordinates: what is pulled from it goes into that part)
//   part [name] | assembly [name] | pick <row> | pick root
//   place dx dy dz <row> [row ...]   (moves objects by a step in mm)
//   turn x|y|z <degrees> cx cy cz <row> [row ...]   (turns them around an axis through a point)
//   copy <row> (an object of its own, no tie to the first) | instance <row> (the same part once
//   more at another place: a change of the part changes all its instances)
//   flat <row>   (the flat pattern of a bent sheet as a new part beside it)
//   delete <row> (with all that lies in it) | undo (takes back the last command of the project)
//   rename <row> <name> | move <row> <assembly row | part row (a sketch only) | root>
//   hide <row> | show <row> | eye on|off <row> (the folder Sketches of a part or an assembly)
//   step.open file "<path>" [as part|assembly] [name <row name>]   (a STEP file: stepin.rs)
//   history <line>   (a line of the history of the active part: a saved part is inserted so)
//   list   (the tree as text: every row with its name, kind, volume and history)
// A row is given by its NAME, in double quotes when it has spaces: pick "Bolt M20x60".
// Names are unique. A bare number is the number of the row in the tree, counted from 0:
// short, but it changes when rows are deleted, so files and scripts should use names.
// Drawing goes to the open sketch (none open: a new one on XY); a pull makes or changes a part
// (which one: see `pull`); every other command goes to the active part (doc.rs)
use crate::doc::Doc;
use crate::model::{Frame, Part, FLOOR_Y, SIDE_YZ, WORLD};

#[derive(Clone)]
pub enum Kind {
    Assembly,
    /// a part; or, with Doc::free, a sketch: an object of its own that only holds its lines
    Part(Box<Doc>),
    /// the part of another row once more; it has only a place of its own
    Instance(usize),
    /// a part of its own (`Node::item`) whose body lies in another row, always a Kind::Part (parts.rs)
    Sharer(usize),
    /// a row repeated in many places: it holds that row and the members (repeats.rs)
    Array(Box<Array>),
    /// the triangles of an STL file to model over: a reference, never a part (underlay.rs)
    Mesh(Box<underlay::Underlay>),
}

#[derive(Clone)]
pub struct Node {
    pub name: String,
    pub parent: Option<usize>,
    pub kind: Kind,
    /// false: hidden by the person (an assembly hides all that lies in it)
    pub shown: bool,
    /// where it stands: moved by this from where it was made (an assembly moves all in it)
    pub shift: [f64; 3],
    /// how it is turned (its three rows are where X, Y, Z of the row point): a point p of
    /// the row lies at turn * p + shift in the assembly above it
    pub turn: Turn,
    /// fixed to a named point of a sketch: the part that has it, the name of the mark, and
    /// whether the row looks the other way. Its origin lies on the mark, its Z along the
    /// normal of that sketch (flipped: against it); the row follows the part.
    pub fixed: Option<(String, String, bool)>,
    /// joined to other parts: (own mark, the other part, its mark). The row is moved,
    /// not turned, so that the first pair of marks lies on one spot; further pairs are
    /// checked.
    pub joined: Vec<(String, String, String)>,
    /// the eye of its folder "Sketches": false hides all sketches that lie in this row
    pub folder: bool,
    /// the number of its part (`Project::items`, parts.rs); 0: none (an assembly, a sketch, an instance: that has the part of its row)
    pub item: usize,
    pub hinge: Option<Hinge>, // of a link of a chain: its two hinge points (repeats_chain.rs)
}

/// where a row stands: a point p of it lies at turn * p + shift
pub type Pose = (Turn, [f64; 3]);

/// the place `at` as something that stands at `above` sees it. Nothing is computed when `above`
/// is the origin or the two are the same, so no digit is lost then
fn seen_from(above: &Pose, at: &Pose) -> Pose {
    if above == at {
        return (ID, [0.0; 3]);
    }
    if *above == (ID, [0.0; 3]) {
        return *at;
    }
    let inv = back(&above.0);
    (mul(&inv, &at.0), apply(&inv, [0, 1, 2].map(|k| at.1[k] - above.1[k])))
}

/// the plane f of a row that stands at `from`, in the coordinates of a row that stands at `to`
fn frame_for(to: &Pose, from: &Pose, f: Frame) -> Frame {
    let (t, s) = seen_from(to, from);
    if (t, s) == (ID, [0.0; 3]) {
        return f;
    }
    let o = apply(&t, f.o);
    Frame { o: [0, 1, 2].map(|k| o[k] + s[k]), u: apply(&t, f.u), v: apply(&t, f.v), n: apply(&t, f.n) }
}

/// a plane of the world by its word. With Y up the planes XZ (the floor) and YZ are seen from
/// the other side
pub fn world_plane(word: &str, up: char) -> Option<(Frame, &'static str)> {
    Some(match (word, up) {
        ("xy", _) => (WORLD, "XY"),
        ("xz", 'y') => (FLOOR_Y, "XZ"),
        ("yz", 'y') => (SIDE_YZ, "YZ"),
        ("xz", _) => (Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 0.0, 1.0], n: [0.0, -1.0, 0.0] }, "XZ"),
        ("yz", _) => (Frame { o: [0.0; 3], u: [0.0, 1.0, 0.0], v: [0.0, 0.0, 1.0], n: [1.0, 0.0, 0.0] }, "YZ"),
        _ => return None,
    })
}

/// a turn as a matrix of three rows
pub type Turn = [[f64; 3]; 3];
pub const ID: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

pub fn mul(a: &Turn, b: &Turn) -> Turn {
    let mut m = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            m[i][j] = (0..3).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

pub fn apply(a: &Turn, p: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| a[i][0] * p[0] + a[i][1] * p[1] + a[i][2] * p[2])
}

/// the turn back
pub fn back(a: &Turn) -> Turn {
    [0, 1, 2].map(|i| [a[0][i], a[1][i], a[2][i]])
}

/// a turn by degrees around the axis x (0), y (1) or z (2)
pub fn around(axis: usize, degrees: f64) -> Turn {
    let (s, c) = degrees.to_radians().sin_cos();
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut m = ID;
    (m[a][a], m[a][b], m[b][a], m[b][b]) = (c, -s, s, c);
    m
}

/// a name cut into words and numbers for sorting: letters without case, a run of digits
/// as one number
pub(crate) fn natural(name: &str) -> Vec<(u8, u64, String)> {
    let mut out: Vec<(u8, u64, String)> = vec![];
    for c in name.chars() {
        let digit = c.to_digit(10);
        match (out.last_mut(), digit) {
            (Some((0, n, _)), Some(d)) => *n = n.saturating_mul(10).saturating_add(d as u64),
            (Some((1, _, s)), None) => s.extend(c.to_lowercase()),
            (_, Some(d)) => out.push((0, d as u64, String::new())),
            (_, None) => out.push((1, 0, c.to_lowercase().collect())),
        }
    }
    out
}

/// the last word of a line of the log: the other part of a cut, fuse, common or sheet.box is
/// hidden (setting model.keep_tool off when the line was given)
pub(crate) const HIDE_TOOL: &str = "hide_tool";

// a command that leaves another part behind, and does change something
fn hides(cmd: &str) -> bool {
    matches!(cmd.split_whitespace().next(), Some("cut" | "fuse" | "common" | "sheet.box")) && !crate::pairs::has_word(cmd, "propose") && !is_applied(cmd)
}

// as `hides`, and a negative body: its tool is out of sight too once it cuts (0.0.91)
fn hides_a_tool(cmd: &str) -> bool {
    hides(cmd) || cmd.split_whitespace().next() == Some("negative") && !crate::pairs::has_word(cmd, "off") && cmd.split_whitespace().nth(1) != Some("change")
}

// the line without one of the words the program writes itself, where such a line may have it (`has`); and whether it was there
fn word_off(cmd: &str, word: &str, has: fn(&str) -> bool) -> (String, bool) {
    if !has(cmd) || !crate::pairs::has_word(cmd, word) {
        return (cmd.to_string(), false);
    }
    (crate::pairs::tokens(cmd).into_iter().filter(|w| w != word).collect::<Vec<_>>().join(" "), true)
}

fn hide_word(cmd: &str) -> (String, bool) {
    word_off(cmd, HIDE_TOOL, hides_a_tool)
}

/// a word at the end of a line of the log: the part that a cut, fuse, common or apply changed, or the part that a copy or a flat
/// pattern made, is the active one after it. The program writes it for a new line when another part was active (copy: when the
/// window copies); a line of a file from before has none and leaves things as they were
pub(crate) const MAKE_ACTIVE: &str = "make_active";

// a cut, fuse or common of whole parts, live or applied
fn combines(cmd: &str) -> bool {
    matches!(cmd.split_whitespace().next(), Some("cut" | "fuse" | "common")) && !crate::pairs::has_word(cmd, "propose") || cmd.starts_with("apply row ")
}

// the lines that make a row beside what is there: with the word the new part is the active one
fn copies(cmd: &str) -> bool {
    matches!(cmd.split_whitespace().next(), Some("copy" | "sheet.flat" | "flat"))
}

fn active_word(cmd: &str) -> (String, bool) {
    word_off(cmd, MAKE_ACTIVE, |c| combines(c) || copies(c))
}

/// the last word of a line of the log that moved a part: its negative bodies went with it (setting negative.follow on when
/// the line was given)
pub(crate) const FOLLOWED: &str = "with_negatives";

// the line without the word with_negatives at its end, and whether it was there
fn follow_word(cmd: &str) -> (&str, bool) {
    match cmd.trim_end().strip_suffix(FOLLOWED).and_then(|l| l.strip_suffix(' ')) {
        Some(l) if l.contains(' ') && !l.ends_with(" name") => (l, true),
        _ => (cmd, false),
    }
}

// the number at the end of a label; a longer run of digits, or one that begins with 0, is text
fn small_number(s: &str) -> Option<u32> {
    if s.is_empty() || s.len() > 6 || s.starts_with('0') || !s.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    s.parse().ok()
}

/// a word at the end of a line `replace ...` of the log: the rows got names with a comma in a number (Bolt M2,5x12,5.1). Other lines say
/// the name itself
pub(crate) const COMMA_NAMES: &str = "comma_names";

/// a name without a dot inside a number, so that the dot before the running number is the only one: "Hole D9.6" is "Hole D9,6"
pub(crate) fn undotted(name: &str) -> String {
    let c: Vec<char> = name.chars().collect();
    let digit = |i: Option<usize>| i.and_then(|i| c.get(i)).is_some_and(char::is_ascii_digit);
    c.iter().enumerate().map(|(i, x)| if *x == '.' && digit(i.checked_sub(1)) && digit(Some(i + 1)) { ',' } else { *x }).collect()
}

// a label as its name and the numbers at its end: Wall hook.1.2 is (Wall hook, [1, 2])
fn parted(label: &str) -> (String, Vec<u32>) {
    let (mut name, mut nums) = (label, vec![]);
    while let Some((front, n)) = name.rsplit_once('.').filter(|p| !p.0.is_empty()).and_then(|(front, n)| Some((front, small_number(n)?))) {
        nums.insert(0, n);
        name = front;
    }
    (name.to_string(), nums)
}

/// no row: no part is active, or no sketch is open
pub const NONE: usize = usize::MAX;

#[path = "project_held.rs"]
mod held;
pub(crate) use held::REFUSED;
#[path = "hands.rs"]
pub(crate) mod hands;
#[path = "project_added.rs"]
mod added;
pub(crate) use added::{entries, entries_old, is_added};
#[path = "repeats.rs"]
mod repeats;
#[path = "holes.rs"]
mod holes;
pub use holes::{Bore, Tools};
pub(crate) use holes::{Mouth, Skin};
#[path = "tools_many.rs"]
mod tools_many;
#[path = "mirror_copy.rs"]
mod mirror_copy;
pub(crate) use repeats::{cut_rounded, hinge_read, line as repeats_line, Hinge};
#[path = "through.rs"]
mod through;
pub(crate) use through::AS_INSTANCE;
pub use repeats::{Array, Way};
#[path = "applying.rs"]
mod applying;
pub(crate) use applying::{is_ours as is_applied, lay as lay_joined, line as applied_line, told as joined_words};
pub(crate) use applying::OneStep;
pub use applying::Joining;
#[path = "part_file.rs"]
mod part_file;
#[path = "lofting.rs"]
mod lofting;
pub(crate) use lofting::{is_loft, line as loft_line};
#[path = "sweeping.rs"]
mod sweeping;
pub(crate) use sweeping::{is_sweep, line as sweep_line};
#[path = "underlay.rs"]
pub(crate) mod underlay;
#[path = "recognising.rs"]
pub(crate) mod recognising;
#[path = "sketch_offset.rs"]
pub(crate) mod sketch_offset;
#[path = "sketch_text.rs"]
pub(crate) mod sketch_text;
#[path = "pointing.rs"]
pub(crate) mod pointing;
#[path = "shelling.rs"]
pub(crate) mod shelling;
#[path = "parts.rs"]
mod parts;
pub(crate) use parts::{line as parts_line, replaced_by};
pub use parts::{Item, Words};

pub struct Project {
    pub nodes: Vec<Node>,
    /// the PARTS: one entry per line of the parts list, by number (parts.rs); the bodies lie in the rows
    pub items: Vec<Item>,
    /// g/cm3 of the materials of the library (the program sets it before every line; not a part of the model)
    pub densities: Vec<(String, f64)>,
    /// setting parts.on_one = split: `material` and `color` given now to some instances of a part give them a part of their own
    pub split_one: bool,
    /// the ACTIVE part (never a sketch): the commands that change a part act on it
    pub part: usize,
    /// the OPEN sketch: what is drawn goes into it, a pull takes it. NONE: no sketch is open,
    /// drawing starts a new one on XY
    pub open: usize,
    /// a pull that is only shown yet changes this part by one step more: the part, and which
    /// step of it was open before
    trial: Option<(usize, usize)>,
    /// the same for a pull through rows (through.rs): the rows whose models are shown changed, and what they are
    shown_only: Vec<(usize, Kind)>,
    /// the assembly that takes new parts and assemblies; None: the root
    pub home: Option<usize>,
    /// for new parts: the height and the quality of round faces
    pub height: f64,
    pub quality: [f64; 2],
    /// the setting model.fillet_tolerance (mm)
    pub fillet_tolerance: f64,
    /// which details of negative bodies are cut into the parts
    pub detail: crate::doc::Detail,
    /// an empty document that stands in while the project has no part at all
    blank: Box<Doc>,
    /// which axis of the world points up, 'z' or 'y': for the export, and for how the planes
    /// XZ and YZ of new sketches lie
    pub up: char,
    /// naming and numbering are kept apart: for the label of a row (what the tree shows and
    /// commands use) its name and its numbers. A label is name.n1.n2...; a row whose label
    /// is not here has a plain name and no numbers.
    names: std::collections::HashMap<String, (String, Vec<u32>)>,
    /// the last number given out for a name (under the numbers before it): numbers run on
    /// and are not used twice, also after a row is deleted
    counts: std::collections::HashMap<String, u32>,
    /// how many palette numbers were given out to parts (Doc::tint); not used twice
    tints: usize,
    /// setting names.number: true = a name the person gives always gets a number ("Base" makes
    /// Base.1), false = only when the name is taken. Read for a line that is given NOW; a line
    /// that is run again (a file, undo) says itself what its row is called, see `given`
    pub number_names: bool,
    /// setting model.keep_tool off: a new cut, fuse, common or sheet.box hides the other part.
    /// The log says it with the word hide_tool, so a line run again does not ask the setting
    pub hide_tools: bool,
    /// what `loft` does when the line does not say (settings loft.between, loft.match)
    pub loft_ruled: bool,
    pub loft_by_length: bool,
    /// the same for `sweep` (settings sweep.seat, sweep.keep)
    pub sweep_zero: bool,
    pub sweep_upright: bool,
    /// how `mesh.section` draws what it finds, and how near (settings mesh.fit, mesh.within_mm)
    pub mesh_fit: (crate::mesh_outline::Fit, f64),
    /// what `mesh.recognise` does when the line does not say (settings recognise.*)
    pub recognising: recognising::Recognising,
    /// the corners of an offset, the side of a shell when their lines do not say (settings offset.corners, shell.side)
    pub offset_sharp: bool,
    pub shell_out: bool,
    /// a plane by a point and a direction: U is always horizontal (setting sketch.direction_axes)
    pub point_level: bool,
    /// a text in a sketch when its line does not say: stroke and gap in heights of a capital (settings text.stroke, text.spacing)
    pub text_stroke: f64,
    pub text_gap: f64,
    /// the running line has that word
    pub hiding: bool,
    /// setting model.delete_repeated = apart: deleting what an array repeats takes the array apart. The log says it
    /// with the word `apart` after delete
    pub take_apart: bool,
    /// setting sketch.inner_outlines = holes: an outline inside a picked one is a hole in it, when the line does not
    /// say (`inner holes|ignore`; the log always says)
    pub inner_holes: bool,
    /// a handle of the tool Move is being dragged and the cuts wait for the button to be let go (setting move.cut):
    /// settle leaves every body as it was cut last and only moves it. Set and taken back by move_drag alone
    pub(crate) cuts_wait: bool,
    /// setting sketch.over_edge = cut: an outline that touches the edge of its face or reaches over it is taken. Asked for new
    /// lines only: a line of a file was possible when it was given
    pub over_edge: bool,
    /// setting negative.follow: the negative bodies of a part go where the part goes (repeats.rs, carry). The log says it with
    /// the word with_negatives, so a line run again does not ask the setting
    pub follow: bool,
    /// the running line has that word
    following: bool,
    /// where the parts with negative bodies, and these bodies, stood when the bodies were made last
    stood: std::collections::HashMap<String, Pose>,
    /// the negative bodies that went with their part since the line began, and those that stay because they cut another
    /// part as well
    carried: Vec<String>,
    left: Vec<String>,
    /// how a tool stands in the coordinates of the part it changes, as it was used last: the same but for the last digits is
    /// the same, so that a part moved with its tools is not made again
    ways: std::collections::HashMap<(String, String), Pose>,
    /// the line that is being run is a new one and names are numbered (run sets it)
    numbering: bool,
    /// names made from numbers have a comma in them although a line is run again (its word comma_names); such a name was made
    commas: bool,
    comma_used: bool,
    /// the label the running line gave to its row, when the log has to write it out
    pinned: Option<String>,
    /// what is wrong with rows fixed to marks or joined by them
    tie_trouble: Vec<String>,
    /// the labels of the selected rows (set by whoever selects: the window, `select`); the
    /// default of the commands that act on existing rows; not part of the model, not logged
    pub selection: Vec<String>,
    /// the STEP files the project has opened (stepin.rs)
    pub imports: crate::stepin::Store,
    /// the commands of a file are run again (App::load, undo): a STEP copy that cannot be read
    /// then does not stop the reading, see `again`
    pub replaying: bool,
    /// the STEP copies that could not be read, and how many later lines wait for them
    missing: Vec<String>,
    waiting: usize,
    /// what the file that is being read has lost (project_held.rs)
    held: held::Held,
    /// this line of the file that is read is refused, whatever it says (tests)
    #[cfg(test)]
    pub refuse_at: Option<usize>,
    /// every command that worked, in order (and marked lines that were refused): undo runs all but the last again
    log: Vec<String>,
    /// for every row with a body: the body at its place in space (what is drawn and picked);
    /// made again by settle after every change
    pub placed: Vec<Option<Part>>,
    /// the numbers models are made with from here on (built_with.rs), and what the lines of the log say of them
    pub(crate) with: crate::built_with::With,
    pub(crate) logged: crate::built_with::With,
    /// the precision of zero the script started with (the head of its file)
    pub(crate) began: f64,
    /// it was read from a file: the numbers of the program do not count for it
    pub(crate) of_file: bool,
    /// numbers a file names and this version does not know
    pub(crate) unknown: Vec<String>,
    /// the section "numbers" of the full file that is being read
    pub(crate) with_read: Option<String>,
    /// the commands as they were written, handles, parameters (hands.rs)
    pub(crate) hands: hands::Hands,
}

impl Project {
    pub fn new() -> Project {
        Project { items: vec![], densities: vec![], split_one: true, number_names: true, hide_tools: false, loft_ruled: false, loft_by_length: false, sweep_zero: false, sweep_upright: false, mesh_fit: (crate::mesh_outline::Fit::Arcs, 0.02), recognising: Default::default(), offset_sharp: false, shell_out: false, point_level: false, text_stroke: 0.125, text_gap: 0.15, take_apart: false, inner_holes: true, over_edge: true, hiding: false, cuts_wait: false, follow: true, following: false, stood: Default::default(), carried: vec![], left: vec![], ways: Default::default(), numbering: false, commas: false, comma_used: false, pinned: None, tints: 0, nodes: vec![], part: NONE, open: NONE, trial: None, shown_only: vec![], home: None, height: 40.0, quality: [num!(mesh.chord.model_new), num!(mesh.chord.model_new_2)], fillet_tolerance: num!(iterate.residual.fillet_general_tolerance), detail: crate::doc::Detail { holes: true, sinks: true, chamfer: 0.0 }, tie_trouble: vec![], imports: Default::default(), replaying: false, missing: vec![], waiting: 0, held: Default::default(), #[cfg(test)] refuse_at: None, selection: vec![], blank: Box::new(Doc::new("", WORLD, "XY")), up: 'z', names: Default::default(), counts: Default::default(), log: vec![], placed: vec![], with: Default::default(), logged: Default::default(), began: cadaster_kernel::numbers::ZERO, of_file: false, unknown: vec![], with_read: None, hands: Default::default() }
    }

    /// the numbers and settings of the program that a project is built with, from another one
    pub(crate) fn take_program(&mut self, of: &Project) {
        (self.height, self.quality, self.fillet_tolerance, self.detail) = (of.height, of.quality, of.fillet_tolerance, of.detail);
        self.densities = of.densities.clone();
        self.imports = of.imports.clone();
    }

    /// what a window shows of a project that is still being built: rows and bodies as they are now, nothing that could be worked on
    pub(crate) fn picture(&self) -> Project {
        let mut p = Project::new();
        p.take_program(self);
        (p.nodes, p.items, p.placed) = (self.nodes.clone(), self.items.clone(), self.placed.clone());
        (p.part, p.open, p.home, p.up) = (self.part, self.open, self.home, self.up);
        (p.names, p.counts, p.tints) = (self.names.clone(), self.counts.clone(), self.tints);
        (p.with, p.logged, p.began, p.of_file) = (self.with.clone(), self.logged.clone(), self.began, self.of_file);
        p
    }

    /// is a STEP file missing that a line of the project needs
    pub(crate) fn waits_for_files(&self) -> bool {
        !self.missing.is_empty()
    }

    /// every command that made this project, in order: running them again on an empty
    /// project gives the same project. This list IS the native file (see app.rs, keep).
    pub fn recipe(&self) -> &[String] {
        &self.log
    }

    /// lines that say with what numbers the next one was run (built_with.rs)
    pub(crate) fn log_more(&mut self, lines: Vec<String>) {
        self.log.extend(lines);
    }

    /// a line put into the log without running it (tests: a line that cannot be run again)
    #[cfg(test)]
    pub fn log_push(&mut self, line: &str) {
        self.log.push(line.to_string());
    }

    /// what `list` does not say: places, ties, names, numbers, what is open (tests)
    #[cfg(test)]
    pub fn inner(&self) -> String {
        let rows: Vec<String> = self.nodes.iter().map(|n| {
            let doc = match &n.kind {
                Kind::Part(d) => format!("{} {:?} {:?} {:?} {:?} {:?} {:?}", d.name, d.history(), d.combined, d.mirror, d.tint, d.body, d.model),
                Kind::Assembly => String::from("assembly"),
                Kind::Instance(s) => format!("instance {s}"),
                Kind::Sharer(s) => format!("sharer {s}"),
                Kind::Array(a) => format!("{a:?}"),
                Kind::Mesh(u) => format!("mesh {} {}", u.file, u.scale),
            };
            format!("{} {:?} {} {} {} {:?} {:?} {:?} {:?} {:?} {doc}", n.name, n.parent, n.item, n.shown, n.folder, n.shift, n.turn, n.fixed, n.joined, n.hinge)
        }).collect();
        let mut names: Vec<String> = self.names.iter().map(|x| format!("{x:?}")).chain(self.counts.iter().map(|x| format!("{x:?}"))).collect();
        names.sort();
        format!("{}\n{:?}\npart {} open {} home {:?} up {} tints {}\n{}", rows.join("\n"), self.items, self.part, self.open, self.home, self.up, self.tints, names.join("\n"))
    }

    /// where a row stands in space: a point p of it lies at turn * p + shift (its own
    /// place and those of the assemblies above it together)
    pub fn pose_of(&self, i: usize) -> (Turn, [f64; 3]) {
        let (t, s) = (self.nodes[i].turn, self.nodes[i].shift);
        match self.nodes[i].parent {
            Some(p) => {
                let (pt, ps) = self.pose_of(p);
                let at = apply(&pt, s);
                (mul(&pt, &t), [at[0] + ps[0], at[1] + ps[1], at[2] + ps[2]])
            }
            None => (t, s),
        }
    }

    fn above(&self, i: usize) -> (Turn, [f64; 3]) {
        self.nodes[i].parent.map_or((ID, [0.0; 3]), |p| self.pose_of(p))
    }

    /// the row that holds the body and the sketches: for an instance its part, else the row itself
    pub fn owner(&self, i: usize) -> usize {
        match self.nodes[i].kind {
            Kind::Sharer(s) => s,
            Kind::Instance(s) => match self.nodes[s].kind {
                Kind::Sharer(h) => h,
                _ => s,
            },
            _ => i,
        }
    }

    /// makes the bodies at their places again; call it after anything that changes a body
    /// or a place without going through run
    pub fn settle(&mut self) {
        self.hold_ties();
        self.place_members();
        if (self.follow && !self.replaying || self.following) && self.carry() {
            // what is tied to a body that went along
            self.hold_ties();
            self.place_members();
        }
        self.note_stood();
        self.place_meshes();
        if !self.cuts_wait {
            // twice: a part may be changed by a part that is itself changed by a third
            crate::times::of("hand_tools", || self.hand_tools());
            crate::times::of("hand_tools", || self.hand_tools());
            crate::times::of("cut_negatives", || self.cut_negatives());
        }
        let since = std::time::Instant::now();
        self.placed = (0..self.nodes.len())
            .map(|i| {
                let Kind::Part(d) = &self.nodes[self.owner(i)].kind else { return None };
                let mut p = d.part.clone()?;
                let (t, s) = self.pose_of(i);
                if s != [0.0; 3] || t != ID {
                    let put = |q: [f64; 3]| {
                        let r = apply(&t, q);
                        [r[0] + s[0], r[1] + s[1], r[2] + s[2]]
                    };
                    p.points.iter_mut().for_each(|q| *q = put(*q));
                    p.middle = put(p.middle);
                    if t != ID {
                        for n in p.normals.iter_mut().flatten() {
                            *n = apply(&t, n.map(f64::from)).map(|v| v as f32);
                        }
                    }
                }
                Some(p)
            })
            .collect();
        crate::times::add("placed", since);
    }

    // every part that is cut by, fused with or crossed with other parts gets their bodies,
    // moved into the coordinates its own body is built in
    fn hand_tools(&mut self) {
        // a point p of a body goes to m * p + t
        type Move = Pose;
        let then = |a: &Move, b: &Move| -> Move {
            let t = apply(&b.0, a.1);
            (mul(&b.0, &a.0), [t[0] + b.1[0], t[1] + b.1[1], t[2] + b.1[2]])
        };
        let inverse = |a: &Move| -> Move {
            let m = back(&a.0);
            let t = apply(&m, a.1);
            (m, [-t[0], -t[1], -t[2]])
        };
        let of_frame = |f: &Frame| -> Move { ([[f.u[0], f.v[0], f.n[0]], [f.u[1], f.v[1], f.n[1]], [f.u[2], f.v[2], f.n[2]]], f.o) };
        let negatives = self.cutters();
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[i].kind else { continue };
            if d.combined.is_empty() {
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    d.set_tools(vec![], vec![], vec![], None);
                }
                continue;
            }
            let Some(mine) = d.base() else { continue };
            let here = then(&of_frame(&mine), &self.pose_of(i));
            // is this part drilled by the fasteners it meets (cut_negatives)? Then its tools come without the holes of the
            // fasteners: a pin across a split would else leave a peg, the hole of the tool, on the part. The part gets
            // every such hole itself
            let drilled = !crate::addons::library::protected(d) && d.negative.is_none() && !negatives.contains(&i);
            let (mut tools, mut names, mut lost, mut ways, mut bores) = (vec![], vec![], vec![], vec![], vec![]);
            let mut zeros = vec![];
            for (how, name) in &d.combined {
                // (a negative body cuts like any other tool)
                let how = &if *how == 'n' { 'c' } else { *how };
                let Some(tool) = self.nodes.iter().position(|n| n.name == *name) else {
                    lost.push(format!("the part {name} it is combined with is gone"));
                    continue;
                };
                // the tool, and the members of the arrays that repeat it (repeats.rs)
                let many = self.holds_many(tool);
                let rows = if many { self.bodies_in(tool) } else if *how == 'm' { vec![tool] } else { self.twins(tool, i) };
                let mut bodies = vec![];
                for j in rows {
                    let Kind::Part(other) = &self.nodes[self.owner(j)].kind else { continue };
                    let Some(part) = other.part.as_ref() else { continue };
                    zeros.push(other.with.zero);
                    if other.body_count() > 1 {
                        lost.push(format!("{name} has {} bodies; such a part cannot be the tool yet", other.body_count()));
                        continue;
                    }
                    // from the coordinates of the other body to those of this one
                    let way = then(&then(&of_frame(&part.base), &self.pose_of(j)), &inverse(&here));
                    if part.tools_failed {
                        lost.push(format!("{} is itself not cut as it should be", self.nodes[j].name));
                    }
                    let key = (self.nodes[i].name.clone(), self.nodes[j].name.clone());
                    let near = |a: &Move| a.1.iter().zip(&way.1).chain(a.0.iter().flatten().zip(way.0.iter().flatten())).all(|(x, y)| (x - y).abs() < num!(iterate.integral.model_hand_tools));
                    let way = self.ways.get(&key).copied().filter(near).unwrap_or(way);
                    ways.push((key, way));
                    let (m, t) = way;
                    let solid = part.undrilled.as_deref().filter(|_| drilled && matches!(self.nodes[j].kind, Kind::Part(_))).unwrap_or(&part.solid);
                    match cadaster_kernel::placed_any(solid, t, [m[0][0], m[1][0], m[2][0]], [m[0][1], m[1][1], m[2][1]], [m[0][2], m[1][2], m[2][2]]) {
                        Ok(b) => {
                            // (a hole by numbers: where it stands, so that it stays one that goes through: holes.rs)
                            let bore = other.bore_seen().filter(|_| *how == 'c').map(|b| Bore { home: b.of == self.nodes[i].name, ..b.moved(&then(&self.pose_of(j), &inverse(&here))) });
                            bodies.push(((*how, b, part.read.as_ref().map(|r| r.uncertainty)), bore));
                        }
                        Err(_) => lost.push(format!("the body of {name} cannot be moved into place for combining")),
                    }
                }
                // (what is common with an array or an assembly is common with all of it together)
                if many && !bodies.is_empty() {
                    let loose = bodies.iter().filter_map(|b| b.0.2).reduce(f64::max);
                    bodies = match tools_many::united(bodies.into_iter().map(|b| b.0.1).collect()) {
                        Ok(b) => vec![((*how, b, loose), None)],
                        Err(e) => { lost.push(format!("{name}: {e}")); vec![] }
                    };
                }
                for (t, b) in repeats::together(*how, bodies) {
                    tools.push(t);
                    bores.push(b);
                }
                names.resize(tools.len(), name.clone());
            }
            self.ways.extend(ways);
            if let Kind::Part(d) = &mut self.nodes[i].kind {
                d.meet(&zeros);
                d.set_tools(tools, bores, names, (!lost.is_empty()).then(|| lost.join(" | ")));
            }
        }
    }

    // a mark of a part in space: the point and the normal of its sketch
    fn mark_in_space(&self, part: &str, mark: &str) -> Result<([f64; 3], [f64; 3]), String> {
        let i = self.nodes.iter().position(|n| n.name == part).ok_or(format!("there is no row named {part}"))?;
        let Kind::Part(d) = &self.nodes[self.owner(i)].kind else { return Err(format!("{part} is not a part")) };
        let (p, n) = d.mark(mark).ok_or(format!("{part} has no mark {mark}"))?;
        let (t, s) = self.pose_of(i);
        let q = apply(&t, p);
        Ok(([q[0] + s[0], q[1] + s[1], q[2] + s[2]], apply(&t, n)))
    }

    // rows that are joined or fixed by marks are put where their marks say; what cannot
    // be done is kept for trouble()
    fn hold_ties(&mut self) {
        self.tie_trouble.clear();
        // joins first (a few rounds: a part may hang on a part that hangs on a third)
        for _ in 0..int!(steps.retries.model_hold_ties) {
            for i in 0..self.nodes.len() {
                let Some((own, other, theirs)) = self.nodes[i].joined.first().cloned() else { continue };
                let name = self.nodes[i].name.clone();
                match (self.mark_in_space(&name, &own), self.mark_in_space(&other, &theirs)) {
                    (Ok((mine, _)), Ok((goal, n))) => {
                        // the marks come to lie on one line square to the sketch of the
                        // other part (the axis of a bolt there); along that line the part
                        // keeps its place, so plates stay stacked as they were put
                        let full = [goal[0] - mine[0], goal[1] - mine[1], goal[2] - mine[2]];
                        let along = full[0] * n[0] + full[1] * n[1] + full[2] * n[2];
                        let step = [0, 1, 2].map(|k| full[k] - n[k] * along);
                        if step.iter().any(|x| x.abs() > num!(iterate.integral.model_hold_ties)) {
                            let own_step = apply(&back(&self.above(i).0), step);
                            for k in 0..3 {
                                self.nodes[i].shift[k] += own_step[k];
                            }
                        }
                    }
                    (Err(e), _) | (_, Err(e)) => self.tie_trouble.push(format!("{name}: join: {e}")),
                }
            }
        }
        for i in 0..self.nodes.len() {
            let name = self.nodes[i].name.clone();
            for (own, other, theirs) in self.nodes[i].joined.iter().skip(1) {
                if let (Ok((a, _)), Ok((b, _))) = (self.mark_in_space(&name, own), self.mark_in_space(other, theirs)) {
                    let off = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                    // only the way across the axis counts
                    let n = self.mark_in_space(other, theirs).map_or([0.0, 0.0, 1.0], |m| m.1);
                    let along = (a[0] - b[0]) * n[0] + (a[1] - b[1]) * n[1] + (a[2] - b[2]) * n[2];
                    let off = (off * off - along * along).max(0.0).sqrt();
                    if off > num!(length.lies_on.model) {
                        self.tie_trouble.push(format!("{name}: mark {own} is {off:.3} mm away from mark {theirs} of {other} (the first pair of marks decides the place; the parts are not turned)"));
                    }
                }
            }
        }
        // then the rows fixed to a mark: origin on the mark, Z along the normal
        for i in 0..self.nodes.len() {
            let Some((part, mark, flip)) = self.nodes[i].fixed.clone() else { continue };
            match self.mark_in_space(&part, &mark) {
                Ok((p, n)) => {
                    let z = if flip { [-n[0], -n[1], -n[2]] } else { n };
                    let seed = if z[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
                    let k = z[0] * seed[0] + z[1] * seed[1] + z[2] * seed[2];
                    let mut x = [0, 1, 2].map(|j| seed[j] - z[j] * k);
                    let l = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
                    x = x.map(|v| v / l);
                    let y = [z[1] * x[2] - z[2] * x[1], z[2] * x[0] - z[0] * x[2], z[0] * x[1] - z[1] * x[0]];
                    // in space the row stands at turn = columns x y z, shift = p; as the
                    // assembly above it sees it
                    let world: Turn = [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]];
                    let (at, as_) = self.above(i);
                    let inv = back(&at);
                    self.nodes[i].turn = mul(&inv, &world);
                    self.nodes[i].shift = apply(&inv, [p[0] - as_[0], p[1] - as_[1], p[2] - as_[2]]);
                }
                Err(e) => self.tie_trouble.push(format!("{}: fix: {e}", self.nodes[i].name)),
            }
        }
    }

    // every negative body (the hole cylinder of a bolt) is cut out of the parts it reaches:
    // parts that are not bought as they are (stock is drilled) and have no negative body themselves. A part with
    // instances is cut where the part itself stands.
    fn cut_negatives(&mut self) {
        let mut all: Vec<(usize, crate::model::Drill)> = vec![];
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[self.owner(i)].kind else { continue };
            if !matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) {
                continue;
            }
            let Some(n) = d.negative_body(self.detail) else { continue };
            let (t, s) = self.pose_of(i);
            let o = apply(&t, n.o);
            all.push((i, crate::model::Drill { o: [o[0] + s[0], o[1] + s[1], o[2] + s[2]], dir: apply(&t, n.dir), ..n }));
        }
        let negatives = self.cutters();
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[i].kind else { continue };
            let free = !crate::addons::library::protected(d) && d.negative.is_none() && !negatives.contains(&i);
            let (t, s) = self.pose_of(i);
            let inv = back(&t);
            let mut mine = vec![];
            if let (true, Some(body)) = (free, d.part.as_ref()) {
                // in the coordinates of the part; only those that come near its body
                let (mid, reach) = (body.middle, body.reach);
                for (_, n) in all.iter().filter(|(j, _)| *j != i) {
                    let o = apply(&inv, [n.o[0] - s[0], n.o[1] - s[1], n.o[2] - s[2]]);
                    let dir = apply(&inv, n.dir);
                    let v = [mid[0] - o[0], mid[1] - o[1], mid[2] - o[2]];
                    let along = v[0] * dir[0] + v[1] * dir[1] + v[2] * dir[2];
                    let off = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2] - along * along).max(0.0).sqrt();
                    let wide = n.profile.iter().fold(0.0f64, |m, q| m.max(q[1]));
                    let (from, to) = (n.profile[0][0], n.profile[n.profile.len() - 1][0]);
                    if off < reach + wide && along > from - reach && along < to + reach {
                        mine.push(crate::model::Drill { o, dir, ..n.clone() });
                    }
                }
            }
            if let Kind::Part(d) = &mut self.nodes[i].kind {
                d.set_drills(mine);
            }
        }
    }

    /// what stands in the way of the holes of fasteners, one line per part
    pub fn trouble(&self) -> Vec<String> {
        let mut all: Vec<String> = self.nodes.iter().filter_map(|n| match &n.kind {
            Kind::Part(d) => d.drill_problem.as_ref().map(|e| format!("{}: {e}", n.name)),
            _ => None,
        }).collect();
        all.extend(self.missing.iter().cloned());
        if self.waiting > 0 {
            all.push(format!("{} later step{} of the project wait{} for the missing STEP file: they are kept", self.waiting, if self.waiting == 1 { "" } else { "s" }, if self.waiting == 1 { "s" } else { "" }));
        }
        // a read body without triangles is shown as its box: say so
        for (i, n) in self.nodes.iter().enumerate() {
            if let (Kind::Part(_), Some(why)) = (&n.kind, self.placed.get(i).and_then(|p| p.as_ref()?.read.as_ref()?.boxed.clone())) {
                all.push(format!("{} is shown as its box only: {why}", n.name));
            }
        }
        all.extend(self.tie_trouble.iter().cloned());
        all
    }

    /// moves rows by a step in space without writing it down (the mouse drags; the command
    /// place writes the whole way down at the end)
    pub fn nudge(&mut self, rows: &[usize], d: [f64; 3]) {
        let count = self.nodes.len();
        for &i in rows.iter().filter(|i| **i < count) {
            // the step as the assembly above the row sees it
            let own = apply(&back(&self.above(i).0), d);
            for k in 0..3 {
                self.nodes[i].shift[k] += own[k];
            }
        }
        self.settle();
    }

    /// where every row stands in what holds it
    pub fn poses(&self) -> Vec<Pose> {
        self.nodes.iter().map(|n| (n.turn, n.shift)).collect()
    }

    /// puts every row where `poses` said (settle comes after)
    pub fn set_poses(&mut self, poses: &[Pose]) {
        if poses.len() == self.nodes.len() {
            self.nodes.iter_mut().zip(poses).for_each(|(n, p)| (n.turn, n.shift) = *p);
            // (all rows are put back at once: nothing is carried along)
            self.note_stood();
        }
    }

    /// takes back the commands after the first `len`, which only moved and turned rows, given
    /// where the rows stood then
    pub fn take_back(&mut self, len: usize, poses: &[Pose]) {
        if poses.len() == self.nodes.len() {
            self.log.truncate(len);
            self.hands.cut(len);
            self.set_poses(poses);
            self.settle();
        }
    }

    /// turns rows around an axis of space through the point c, without writing it down
    pub fn spin(&mut self, rows: &[usize], axis: usize, degrees: f64, c: [f64; 3]) {
        let r = around(axis, degrees);
        let count = self.nodes.len();
        for &i in rows.iter().filter(|i| **i < count) {
            let (pt, ps) = self.above(i);
            let inv = back(&pt);
            // in space: w' = r (w - c) + c; then back into the assembly above the row
            let w = apply(&pt, self.nodes[i].shift);
            let w = [0, 1, 2].map(|k| w[k] + ps[k] - c[k]);
            let w = apply(&r, w);
            self.nodes[i].shift = apply(&inv, [0, 1, 2].map(|k| w[k] + c[k] - ps[k]));
            self.nodes[i].turn = mul(&inv, &mul(&r, &mul(&pt, &self.nodes[i].turn)));
        }
        self.settle();
    }

    /// the row that is worked on: the open sketch, else the active part, else NONE
    pub fn at(&self) -> usize {
        if self.sketch_open() { self.open } else { self.part }
    }

    /// what is worked on: the open sketch, else the active part
    pub fn doc(&self) -> &Doc {
        self.nodes.get(self.at()).and_then(|_| self.doc_at(self.at())).unwrap_or(&self.blank)
    }

    /// the open sketch; with none open an empty one
    pub fn sketch_doc(&self) -> &Doc {
        if self.sketch_open() { self.doc() } else { &self.blank }
    }

    pub fn doc_mut(&mut self) -> &mut Doc {
        let at = self.at();
        let at = if at < self.nodes.len() { self.owner(at) } else { at };
        match self.nodes.get_mut(at).map(|n| &mut n.kind) {
            Some(Kind::Part(d)) => d,
            _ => &mut self.blank,
        }
    }

    /// the active part, whether a sketch is open or not
    pub fn part_doc(&self) -> &Doc {
        self.nodes.get(self.part).and_then(|_| self.doc_at(self.part)).unwrap_or(&self.blank)
    }

    pub fn part_doc_mut(&mut self) -> &mut Doc {
        let at = if self.part < self.nodes.len() { self.owner(self.part) } else { self.part };
        match self.nodes.get_mut(at).map(|n| &mut n.kind) {
            Some(Kind::Part(d)) => d,
            _ => &mut self.blank,
        }
    }

    /// false: no part is active (the project has none)
    pub fn has_part(&self) -> bool {
        matches!(self.nodes.get(self.part).map(|n| &n.kind), Some(Kind::Part(_) | Kind::Sharer(_) | Kind::Instance(_)))
    }

    /// a sketch is open
    pub fn sketch_open(&self) -> bool {
        self.open < self.nodes.len() && self.is_sketch(self.open)
    }

    pub fn is_sketch(&self, i: usize) -> bool {
        matches!(&self.nodes[i].kind, Kind::Part(d) if d.free)
    }

    /// the sketches that lie in a row (its folder "Sketches")
    pub fn sketches_in(&self, i: usize) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&c| self.nodes[c].parent == Some(i) && self.is_sketch(c)).collect()
    }

    /// shown, and so is every row above it; a sketch in a part or an assembly: its folder too
    pub fn visible(&self, i: usize) -> bool {
        self.nodes[i].shown && self.nodes[i].parent.is_none_or(|p| self.visible(p) && (self.nodes[p].folder || !self.is_sketch(i)))
    }

    // a drawing command went into the open sketch: when that was hidden it is shown again, with the
    // folder and the rows it lies in, and the answer says so
    fn show_drawn(&mut self, said: String) -> String {
        if self.visible(self.open) {
            return said;
        }
        let mut names = vec![];
        let mut row = Some(self.open);
        while let Some(i) = row {
            if !self.nodes[i].shown {
                self.nodes[i].shown = true;
                names.push(self.nodes[i].name.clone());
            }
            row = self.nodes[i].parent;
        }
        if let Some(p) = self.nodes[self.open].parent.filter(|p| !self.nodes[*p].folder) {
            self.nodes[p].folder = true;
            names.push(format!("the sketches of {}", self.nodes[p].name));
        }
        format!("{said}; shown again: {}", names.join(", "))
    }

    /// the part the open sketch lies on and pulls into (sketch add|cut on a face); None: what is
    /// pulled from it is a part of its own
    pub fn tied(&self, sketch: usize) -> Option<usize> {
        let Kind::Part(d) = &self.nodes.get(sketch)?.kind else { return None };
        let label = &d.face.as_ref()?.part;
        // (also an instance, or a part on a shared model: the sketch was begun on its face)
        (0..self.nodes.len()).find(|&i| self.nodes[i].name == *label && self.is_place(i))
    }

    /// the part a revolve of a free sketch cuts into or adds to: the active one, when it has a body
    pub(crate) fn turn_target(&self) -> Option<usize> {
        Some(self.part).filter(|&p| self.has_part() && self.empty_part().is_none() && !self.is_sketch(p))
    }

    /// the active part while it is empty (made with `part`): the next body goes into it
    pub fn empty_part(&self) -> Option<usize> {
        match &self.nodes.get(self.part)?.kind {
            Kind::Part(d) if d.empty() => Some(self.part),
            _ => None,
        }
    }

    // the sketch `s` as the next step of the part `t` it lies on
    fn with_step(&self, s: usize, t: usize) -> Result<Box<Doc>, String> {
        let frame = frame_for(&self.pose_of(t), &self.pose_of(s), match &self.nodes[s].kind {
            Kind::Part(d) => d.frame(),
            _ => return Err(String::from("not a sketch")),
        });
        let (Kind::Part(sk), Kind::Part(part)) = (&self.nodes[s].kind, &self.nodes[t].kind) else { return Err(String::from("not a part")) };
        let mut d = part.clone();
        d.cancel_preview();
        d.take_step(sk, frame);
        Ok(d)
    }

    /// shows what a pull of the open sketch would give without writing it down: on the part it
    /// lies on, or as a body in the sketch itself. End it with a command or cancel_preview
    pub fn preview(&mut self, m: crate::doc::Make) -> Result<(), String> {
        if let Some(e) = self.pull_locked() {
            return Err(e);
        }
        self.end_through();
        let turned = m.how == crate::model::How::Turn && m.op != crate::doc::Op::New;
        let onto = self.sketch_open().then(|| self.tied(self.open).or(self.turn_target().filter(|_| turned))).flatten();
        // (the preview of before was shown on another part, or in the sketch)
        if self.trial.is_some_and(|t| Some(t.0) != onto) {
            self.end_trial();
        } else if onto.is_some() && self.trial.is_none() {
            self.doc_mut().cancel_preview();
        }
        let Some(t) = onto else { return self.doc_mut().preview(m) };
        if self.trial.is_none() {
            let was = match &self.nodes[t].kind {
                Kind::Part(d) => d.sketches().1,
                _ => 0,
            };
            self.nodes[t].kind = Kind::Part(self.with_step(self.open, t)?);
            self.trial = Some((t, was));
        }
        let choice = self.doc().region_choice();
        let leans = self.doc().lean_choice();
        match &mut self.nodes[t].kind {
            Kind::Part(d) => {
                d.set_region_choice(choice);
                d.choose_leans(leans);
                d.preview(m)
            }
            _ => Ok(()),
        }
    }

    /// ends a preview: everything is as it was before
    pub fn cancel_preview(&mut self) {
        self.end_trial();
        self.doc_mut().cancel_preview();
    }

    fn end_trial(&mut self) {
        self.end_through();
        let Some((t, at)) = self.trial.take() else { return };
        if let Some(Kind::Part(d)) = self.nodes.get_mut(t).map(|n| &mut n.kind) {
            d.cancel_preview();
            d.drop_step(at);
        }
    }

    /// the part a preview is shown on: the one the open sketch lies on, else the sketch itself
    pub fn preview_doc(&self) -> &Doc {
        match self.trial.map(|t| t.0).or(self.shown_only.first().map(|t| t.0)).and_then(|t| self.nodes.get(t)).map(|n| &n.kind) {
            Some(Kind::Part(d)) => d,
            _ => self.doc(),
        }
    }

    /// the parts that lie in a node at any depth (a part gives itself)
    pub fn parts_in(&self, i: usize) -> Vec<usize> {
        match self.nodes[i].kind {
            Kind::Part(_) | Kind::Sharer(_) => vec![i],
            _ => (0..self.nodes.len()).filter(|&c| self.nodes[c].parent == Some(i)).flat_map(|c| self.parts_in(c)).collect(),
        }
    }

    // a row from its label, from its name without the number, or from its number in the tree.
    // This is the one place where a name in a command becomes a row
    pub(crate) fn find(&self, word: &str) -> Result<usize, String> {
        if let Some(i) = self.nodes.iter().position(|n| n.name == word) {
            return Ok(i);
        }
        // the number left out: "Spring" is Spring.1 when no other row is called Spring.<number>.
        // A label that was given out once (Spring.1, deleted since) never means another row
        let gone = word.rsplit_once('.').and_then(|(front, n)| Some((front, small_number(n)?))).is_some_and(|(front, n)| self.counts.iter().any(|(k, last)| *last >= n && k.replacen('\u{1}', "", 1) == front));
        if !gone {
            let named: Vec<usize> = (0..self.nodes.len()).filter(|&i| self.nodes[i].name.strip_prefix(word).is_some_and(|r| r.starts_with('.') && r[1..].split('.').all(|n| small_number(n).is_some()))).collect();
            match named[..] {
                [] => {}
                [i] => return Ok(i),
                // (the members of an array are called by what it repeats: that one is meant)
                _ if named.iter().filter(|&&i| self.member_of(i).is_none()).count() == 1 => return Ok(named.into_iter().find(|&i| self.member_of(i).is_none()).unwrap_or(0)),
                _ => return Err(format!("{} rows are called {word}: {}. Write the name with its number", named.len(), named.iter().map(|&i| self.name_of(i)).collect::<Vec<_>>().join(", "))),
            }
        }
        // a script of before 0.0.112 says "Hole D9.6.1" where the hole is called "Hole D9,6.1" now, and the other way round
        let dots = |n: &str| n.replace(',', ".");
        if word.contains([',', '.']) {
            if let Some(i) = self.nodes.iter().position(|n| n.name.contains([',', '.']) && dots(&n.name) == dots(word)) {
                return Ok(i);
            }
        }
        // files from before 0.0.25 wrote the number after a space: "Part 2" is Part.2 now
        if let Some((name, n)) = word.rsplit_once(' ').filter(|(_, n)| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())) {
            let label = format!("{name}.{n}");
            if let Some(i) = self.nodes.iter().position(|x| x.name == label) {
                return Ok(i);
            }
        }
        word.parse::<usize>().ok().filter(|i| *i < self.nodes.len()).ok_or(format!("there is no row named {word}"))
    }

    /// the turn that brings the world into a file whose up axis is `to`: nothing when it
    /// is the up axis of the project, else a quarter turn about X
    pub fn export_turn(&self, to: char) -> Turn {
        match (self.up, to) {
            ('y', 'z') => [[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]],
            ('z', 'y') => [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
            _ => ID,
        }
    }

    fn taken(&self, label: &str) -> bool {
        self.nodes.iter().any(|n| n.name == label)
    }

    fn clean(wish: &str) -> String {
        let wish: String = wish.chars().filter(|c| *c != '"').collect();
        if wish.trim().is_empty() { String::from("Row") } else { wish.trim().to_string() }
    }

    // a label for a row the program names: the name and the next number of that name (a copy of
    // Part.1 is Part.2). With numbers under (an instance of Part.2): the next number below them
    // (Part.2.1): the second number says which instance of that part it is. A label
    // that a row has already is passed over.
    fn numbered(&mut self, name: &str, under: &[u32]) -> String {
        let name = Self::clean(name);
        let dotted = |v: &[u32]| v.iter().map(|n| format!(".{n}")).collect::<String>();
        let key = format!("{name}\u{1}{}", dotted(under));
        loop {
            let n = self.counts.entry(key.clone()).or_insert(0);
            *n += 1;
            let mut nums = under.to_vec();
            nums.push(*n);
            let label = format!("{name}{}", dotted(&nums));
            if !self.taken(&label) {
                self.names.insert(label.clone(), (name, nums));
                return label;
            }
        }
    }

    /// the label for a name the program makes from numbers (Hole D9,6; Weld stud M8x12,5). Up to 0.0.111 such a name had dots in its numbers:
    /// a line of a file without the name in it gives that name again, a new line is written with its name
    fn made_name(&mut self, plain: &str) -> String {
        let name = undotted(plain);
        if name == plain || self.replaying && !self.commas {
            return self.numbered(plain, &[]);
        }
        let label = self.numbered(&name, &[]);
        self.comma_used = true;
        self.pinned = Some(label.clone());
        label
    }

    /// the label for the name a person gave to a row. `exact` (the line says exact_name, every
    /// line of the log does that was run with names.number = always): this label and no other.
    /// Else, in a new line with names.number = always: the name and its next number; a name
    /// that ends in a number already (Bracket.7) stays as it is when it is free, and gets the
    /// next free number of that name when it is taken (Bracket.8). Else the rule of on_clash (`fresh`),
    /// which is also how the lines of older files are read. `now`: the label the row has (rename)
    fn given(&mut self, wish: &str, exact: bool, now: Option<&str>) -> String {
        let wish = Self::clean(wish);
        if !exact && !self.numbering {
            return self.fresh(&wish);
        }
        let numbered = wish.rsplit_once('.').is_some_and(|(front, n)| !front.is_empty() && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
        let label = match now {
            // Base.1 renamed to Base: it is called that already
            Some(now) if !exact && !numbered && now.rsplit_once('.').is_some_and(|(front, n)| front == wish && small_number(n).is_some()) => now.to_string(),
            _ if (exact || numbered) && !self.taken(&wish) => wish.clone(),
            // (the second number belongs to instances: Bracket.7 that is taken gives the next
            // free first number)
            _ => {
                let (name, _) = parted(&wish);
                self.numbered(&name, &[])
            }
        };
        // the same bookkeeping whether the number was found now or is read from the log
        let (name, nums) = parted(&label);
        if let Some((last, under)) = nums.split_last() {
            let key = format!("{name}\u{1}{}", under.iter().map(|n| format!(".{n}")).collect::<String>());
            let count = self.counts.entry(key).or_insert(0);
            *count = (*count).max(*last);
        }
        self.names.insert(label.clone(), (name, nums));
        if !exact || label != wish {
            self.pinned = Some(label.clone());
        }
        label
    }

    // a label for a name of the program or of a file, or for a given name with names.number =
    // on_clash: the name as it is; when a row has it already, a number is added (names never clash)
    pub(crate) fn fresh(&mut self, wish: &str) -> String {
        let wish = Self::clean(wish);
        if self.taken(&wish) {
            return self.numbered(&wish, &[]);
        }
        self.names.insert(wish.clone(), (wish.clone(), vec![]));
        wish
    }

    /// the name of a row and its numbers, apart
    pub fn split(&self, i: usize) -> (String, Vec<u32>) {
        let label = &self.nodes[i].name;
        self.names.get(label).cloned().unwrap_or((label.clone(), vec![]))
    }

    /// a row as a command names it: its name in quotes
    pub fn name_of(&self, i: usize) -> String {
        format!("\"{}\"", self.nodes[i].name)
    }

    // the tree as text, a line per row
    pub fn list(&self) -> String {
        let mut out = vec![];
        let cutters = self.cutters();
        for (depth, i, folder) in self.tree() {
            let n = &self.nodes[i];
            if folder {
                out.push(format!("{}Sketches: {}{}", "  ".repeat(depth), self.sketches_in(i).len(), if n.folder { "" } else { ", hidden" }));
                continue;
            }
            let what = match &n.kind {
                Kind::Assembly => String::from("assembly"),
                Kind::Instance(s) => format!("instance of \"{}\"", self.nodes[*s].name),
                Kind::Mesh(u) => u.words(),
                Kind::Array(a) => format!("array of \"{}\": {}{}", a.source, a.words(), if a.members() < a.places() { format!("; {} stand", a.members()) } else { String::new() }),
                Kind::Part(_) | Kind::Sharer(_) => {
                    let d = self.doc_at(i).unwrap_or(&self.blank);
                    let mut body = match (&d.part, &d.missing) {
                        (Some(p), _) if d.apart() => format!("{}, TWO BODIES: the two spirals are not united", p.about()),
                        (Some(p), _) if p.read.is_some() => p.about(),
                        (Some(p), _) if d.body_count() > 1 => format!("{:.3} mm3, {} faces, {} bodies", p.volume, p.faces, d.body_count()),
                        (Some(p), _) => format!("{:.3} mm3, {} faces", p.volume, p.faces),
                        (None, Some(why)) => format!("no body: {why}"),
                        (None, None) => String::from("no body"),
                    };
                    if let Some(p) = d.part.as_ref().filter(|p| p.holes > 0) {
                        body += &format!(", {} cut by negative bodies", p.holes);
                    }
                    if let Some(e) = &d.drill_problem {
                        body += &format!(", NOT cut: {e}");
                    }
                    if !crate::addons::library::protected(d) && cutters.contains(&i) {
                        body += ", a cutting tool: not drilled by fasteners";
                    }
                    body += &self.tool_words(i);
                    body += &self.item_words(i);
                    if let Kind::Sharer(h) = n.kind {
                        body += &format!("; the model of \"{}\"", self.nodes[h].name);
                    }
                    if let Some(s) = &d.standard {
                        body += &format!("; {}: {s}", if crate::addons::library::protected(d) { "standard" } else { "stock" });
                        // the row of the size table that gave the numbers
                        if let Some((library, key)) = &d.made_from {
                            body += &format!(" ({library} {key})");
                        }
                    }
                    if let Some(n) = d.negative {
                        body += &format!("; negative body D{} from {} to {}{}", n.dia, n.from, n.to, match n.sink {
                            crate::doc::Sink::None => String::new(),
                            crate::doc::Sink::Cone { dia, angle } => format!(", countersink D{dia} {angle} deg"),
                            crate::doc::Sink::Step { dia, depth } => format!(", counterbore D{dia} x {depth}"),
                        });
                    }
                    if d.print.is_some() && d.thread_angle != 60.0 {
                        body += &format!("; printed thread at {} deg", d.thread_angle);
                    }
                    // how the part was made: its history, no sketches
                    let steps: Vec<String> = d.sketches().0.iter().enumerate().map(|(k, s)| format!("{} {s}", k + 1)).collect();
                    let aux = d.aux_summary();
                    let aux = if aux.is_empty() { aux } else { format!("; open sketch: {aux}") };
                    match d.free {
                        true => format!("sketch on {}, {} closed outline(s){aux}", d.plane_name(), d.islands().len()),
                        false if d.missing.is_some() => format!("part, {body}"),
                        false if d.empty() => String::from("part, empty: the next body pulled from a sketch goes into it while it is active"),
                        // a read part: its history begins with the line of the file
                        false if d.read.is_some() => format!("part, {body}; {}", std::iter::once(&steps[0][2..]).chain(steps[1..].iter().map(String::as_str)).collect::<Vec<_>>().join("; step ")),
                        false => format!("part, {body}; history: {}", steps.join(" | ")),
                    }
                }
            };
            let marks = format!("{}{}", if i == self.part { ", active" } else if i == self.open { ", open" } else { "" }, if n.shown { "" } else { ", hidden" });
            out.push(format!("{}\"{}\": {what}{marks}", "  ".repeat(depth), n.name));
        }
        out.join("\n")
    }

    fn row(&self, w: &[&str], at: usize) -> Result<usize, String> {
        match w.get(at) {
            Some(word) => self.find(word),
            None => Err(String::from("the name of a row is missing")),
        }
    }

    #[allow(dead_code)]
    fn row_by_number(&self, w: &[&str], at: usize) -> Result<usize, String> {
        w.get(at).and_then(|s| s.parse::<usize>().ok()).filter(|i| *i < self.nodes.len()).ok_or(String::from("there is no such row"))
    }

    /// the tree as rows from top to bottom: how deep a node lies, and its number
    #[cfg(test)]
    pub fn rows(&self) -> Vec<(usize, usize)> {
        self.tree().into_iter().filter(|r| !r.2).map(|r| (r.0, r.1)).collect()
    }

    /// the same with the folders "Sketches": (depth, row, true) is the folder of that part or
    /// assembly, there when at least one sketch lies in it
    pub fn tree(&self) -> Vec<(usize, usize, bool)> {
        let mut out = vec![];
        self.rows_under(None, 0, &mut out);
        out
    }

    fn rows_under(&self, parent: Option<usize>, depth: usize, out: &mut Vec<(usize, usize, bool)>) {
        // sketches first (in a part or an assembly: in their folder), then assemblies and parts;
        // each group by name (digits in a name count as numbers: M8 before M10), then by its numbers
        let mut kids: Vec<usize> = (0..self.nodes.len()).filter(|&i| self.nodes[i].parent == parent).collect();
        kids.sort_by_cached_key(|&i| {
            let (name, nums) = self.split(i);
            (!self.is_sketch(i), natural(&name), nums, i)
        });
        if let (Some(p), Some(true)) = (parent, kids.first().map(|&i| self.is_sketch(i))) {
            out.push((depth, p, true));
        }
        for i in kids {
            let deeper = usize::from(parent.is_some() && self.is_sketch(i));
            out.push((depth + deeper, i, false));
            self.rows_under(Some(i), depth + deeper + 1, out);
        }
    }

    /// the last line that changed something: `activate` only chooses, as `undo` sees it (tests)
    #[cfg(test)]
    pub(crate) fn last_step(&self) -> &str {
        self.log.iter().rev().find(|c| !c.starts_with("activate ")).map_or("", String::as_str)
    }

    /// (`run` in hands.rs calls it and notes what it made)
    fn run_was(&mut self, cmd: &str) -> Result<String, String> {
        self.end_trial();
        if cmd.trim() == "undo" {
            // choosing a row is not a change: it goes together with the change before it
            // (a refused line of a file is kept: it did nothing that could be undone)
            let Some(at) = self.log.iter().rposition(|c| !c.starts_with("activate ") && !held::is_mark(c) && !crate::built_with::is_line(c)) else { return Err(String::from("nothing to undo")) };
            // (what one drag wrote in several lines goes back as one: shifting.rs)
            let (last, mut at) = (at, crate::shifting::joined_from(&self.log, at));
            // (a command that was several lines goes back as one: hands.rs)
            self.hands.said.resize(self.log.len(), hands::Said::default());
            while at > 0 && self.hands.said[at].joined {
                at -= 1;
            }
            let gone = self.log[last].clone();
            // all of it is done with copies: a line that cannot be run again changes nothing
            let log: Vec<String> = self.log.iter().enumerate().filter(|(i, c)| *i < at || held::is_mark(c)).map(|(_, c)| c.clone()).collect();
            let said: Vec<hands::Said> = self.hands.said.iter().zip(&self.log).enumerate().filter(|(i, (_, c))| *i < at || held::is_mark(c)).map(|(_, (s, _))| s.clone()).collect();
            let sets = self.hands.params.all.iter().filter_map(|p| p.set.clone().map(|n| (p.name.clone(), n))).collect();
            let mut fresh = Project::new();
            (fresh.height, fresh.quality, fresh.detail, fresh.fillet_tolerance) = (self.height, self.quality, self.detail, self.fillet_tolerance);
            (fresh.imports, fresh.replaying, fresh.number_names) = (self.imports.clone(), true, self.number_names);
            (fresh.densities, fresh.split_one) = (self.densities.clone(), self.split_one);
            // (as the file begins; the lines of the log say the rest)
            (fresh.began, fresh.with.zero, fresh.logged.zero, fresh.of_file) = (self.began, self.began, self.began, self.of_file);
            fresh.again_from(&log, &said, sets, &mut |fresh, c| {
                if held::is_mark(c) {
                    fresh.run_mark(c);
                    return Ok(());
                }
                // (a flat pattern is laid beside the bodies as they stand: without this it jumped at every undo)
                if matches!(c.split_whitespace().next(), Some("sheet.flat" | "flat")) {
                    fresh.settle();
                }
                let done = fresh.apply(c);
                fresh.again(done).map_err(|e| format!("undo: the project cannot be made again without its last line: \"{c}\": {e}. Nothing is changed")).map(|_| ())
            })?;
            (fresh.hands.said, fresh.hands.before_set) = (said, std::mem::take(&mut self.hands.before_set));
            (fresh.replaying, fresh.follow) = (self.replaying, self.follow);
            fresh.log = log;
            fresh.settle();
            // (what was set since then counts for what comes)
            (fresh.with, fresh.unknown) = (self.with.clone(), std::mem::take(&mut self.unknown));
            *self = fresh;
            return Ok(format!("undone: {}", gone.split_whitespace().next().unwrap_or("")));
        }
        // a file that was added: the entry is run as it stands (project_added.rs)
        if is_added(cmd) {
            let said = self.apply(cmd)?;
            self.settle();
            self.log.push(cmd.to_string());
            return Ok(said);
        }
        // with what numbers the script goes on, and the precision of a model (built_with.rs)
        if crate::built_with::is_line(cmd) {
            let said = self.number_line(cmd)?;
            self.log.push(cmd.trim().to_string());
            return Ok(said);
        }
        if crate::built_with::is_precision(cmd) {
            if cmd.split_whitespace().count() == 1 {
                return Ok(self.precision_words());
            }
            let had = self.gaps();
            let (line, mut said) = self.precision_line(cmd)?;
            self.settle();
            self.log_numbers();
            self.log.push(line);
            said += &self.new_gaps(&had);
            return Ok(said);
        }
        if !self.replaying {
            if cmd.split_whitespace().next() == Some("undo") {
                return Err(String::from("undo takes back one line and has no words after it: write undo once for every line"));
            }
            crate::pairs::quote_in_name(cmd)?;
        }
        let line;
        let cmd = match cmd.split_whitespace().next() {
            Some("step.open") => {
                line = self.open_line(cmd)?;
                line.0.as_str()
            }
            Some("stl.open") if !self.replaying => {
                line = (self.mesh_line(cmd)?, vec![]);
                line.0.as_str()
            }
            _ => {
                line = (String::new(), vec![]);
                cmd
            }
        };
        let (cmd, follows) = follow_word(cmd);
        let (cmd, mut active) = active_word(cmd);
        let (cmd, mut hide) = hide_word(&cmd);
        // the rows a pull goes through (through.rs)
        let (cmd, through) = through::row_word(&cmd);
        let cmd = cmd.as_str();
        // a cut that is applied: the places as numbers and the body of the tool come into the line (applying.rs)
        let applied;
        let (cmd, applied_said) = match is_applied(cmd) && !self.replaying {
            true => {
                let (l, said) = self.applied_form(cmd)?;
                applied = l;
                (applied.as_str(), said)
            }
            false => (cmd, vec![]),
        };
        // a loft: its sketches and every choice are written out (lofting.rs)
        let lofted;
        let (cmd, applied_said) = match is_loft(cmd) && !self.replaying {
            true => {
                let (l, said) = self.loft_form(cmd)?;
                lofted = l;
                (lofted.as_str(), said)
            }
            false => (cmd, applied_said),
        };
        // an offset in a sketch and a shell the same way (sketch_offset.rs, shelling.rs)
        let beside;
        let (cmd, applied_said) = match (sketch_offset::is_offset(cmd), shelling::is_shell(cmd)) {
            (true, _) | (_, true) if !self.replaying => {
                let (l, said) = if sketch_offset::is_offset(cmd) { self.offset_form(cmd)? } else { self.shell_form(cmd)? };
                beside = l;
                (beside.as_str(), said)
            }
            _ => (cmd, applied_said),
        };
        // a helper line that goes (aux helper <n> off) is called by its lasting number
        let away = self.helper_off(cmd);
        let cmd = away.as_deref().unwrap_or(cmd);
        // a point and a direction become a plane in numbers (pointing.rs)
        let aimed;
        let (cmd, applied_said) = match if self.replaying { None } else { self.aimed_form(cmd)? } {
            Some((l, said)) => {
                aimed = l;
                (aimed.as_str(), said)
            }
            None => (cmd, applied_said),
        };
        let rod;
        let (cmd, applied_said) = match pointing::is_rod(cmd) && !self.replaying {
            true => {
                let (l, said) = self.rod_form(cmd)?;
                rod = l;
                (rod.as_str(), said)
            }
            false => (cmd, applied_said),
        };
        // a text: the outlines of its strokes (sketch_text.rs)
        let letters;
        let (cmd, applied_said) = match sketch_text::is_text(cmd) && !self.replaying {
            true => {
                let (l, said) = self.text_form(cmd)?;
                letters = l;
                (letters.as_str(), said)
            }
            false => (cmd, applied_said),
        };
        // the section of a mesh: what the plane cuts is found and written out (underlay.rs)
        let cut_mesh;
        let (cmd, applied_said) = match underlay::is_section(cmd) && !self.replaying {
            true => {
                let (l, said) = self.mesh_form(cmd)?;
                cut_mesh = l;
                (cut_mesh.as_str(), said)
            }
            false => (cmd, applied_said),
        };
        // a mesh that becomes a part: the body is found and written out (recognising.rs)
        let recognised;
        let (cmd, applied_said) = match recognising::is_recognise(cmd) && !self.replaying {
            true => {
                let (l, said) = self.recognise_form(cmd)?;
                recognised = l;
                (recognised.as_str(), said)
            }
            false => (cmd, applied_said),
        };
        // a sweep the same way (sweeping.rs)
        let swept;
        let (cmd, applied_said) = match is_sweep(cmd) && !self.replaying {
            true => {
                let (l, said) = self.sweep_form(cmd)?;
                swept = l;
                (swept.as_str(), said)
            }
            false => (cmd, applied_said),
        };
        // the pair form with every value written out is what the log keeps
        let ctx = self.pair_ctx();
        let (canon, mut defaults) = match crate::pairs::normalize(cmd, &ctx)? {
            Some(n) => (n.canon, [n.defaults, line.1].concat()),
            None => (cmd.trim().to_string(), vec![]),
        };
        defaults.extend(applied_said);
        // regions named by ids are logged as points inside them (doc_regions.rs)
        let canon = {
            let (line, said) = self.repeats_form(&canon)?;
            defaults.extend(said);
            line
        };
        let canon = match self.takes_form(&canon) {
            Err(_) if self.replaying && !self.missing.is_empty() => canon,
            other => {
                let (canon, said) = other?;
                defaults.extend(said);
                canon
            }
        };
        // what the parts of a copied assembly become is written out; what cannot be is refused here,
        // before anything is copied
        let canon = match self.copy_form(&canon) {
            Err(_) if self.replaying && !self.missing.is_empty() => canon,
            other => {
                let (canon, filled) = other?;
                defaults.extend(filled.map(String::from));
                canon
            }
        };
        // some instances of a part only: they get a part of their own (parts.rs)
        let canon = match self.part_form(&canon) {
            Err(_) if self.replaying && !self.missing.is_empty() => canon,
            other => other?.0,
        };
        let canon = self.active_form(canon);
        let (canon, beside) = self.through_form(canon, through)?;
        // a cut anywhere: a height above 0 goes into the material (pulling.rs)
        let turned = if self.replaying { None } else { self.cut_side(&canon) };
        let canon = turned.as_ref().map_or(canon, |t| t.0.clone());
        // a protected standard part is not changed. A line of a file is run again: what was
        // possible when it was given stays as it is
        if !self.replaying {
            self.guard(&canon)?;
        }
        // whether the other part is hidden is settled now, not when the line is run again
        hide |= self.hide_tools && !self.replaying && hides_a_tool(&canon);
        let canon = if hide { format!("{canon} {HIDE_TOOL}") } else { canon };
        // the part that is changed is the active one after it
        active |= !self.replaying && self.combined_row(&canon).is_some_and(|i| !self.has_part() || self.owner(self.part) != self.owner(i));
        let canon = if active { format!("{canon} {MAKE_ACTIVE}") } else { canon };
        if !self.replaying && canon.starts_with("delete row ") {
            self.tools_kept(&canon)?;
        }
        // a line of a file is run again: its names are what the file says, not what the setting
        // is today
        self.numbering = self.number_names && !self.replaying;
        (self.pinned, self.comma_used) = (None, false);
        // a line that fails uses up no number: it is not in the log, a replay does not know it
        let was = (self.names.clone(), self.counts.clone());
        (self.carried, self.left) = (vec![], vec![]);
        let was_following = std::mem::replace(&mut self.following, follows);
        let had = if self.replaying { vec![] } else { self.gaps() };
        let said = self.apply(&canon).map_err(|e| self.cut_went(&canon, turned.is_some(), e));
        if said.is_err() {
            (self.names, self.counts) = was;
        }
        self.numbering = false;
        let said = self.again(said);
        self.settle();
        crate::times::of("face_borders", || self.face_borders());
        self.following = was_following;
        let mut said = said?;
        let canon = if follows || !self.carried.is_empty() { format!("{canon} {FOLLOWED}") } else { canon };
        if !self.carried.is_empty() {
            said += &format!("; with {}: {}", if self.carried.len() == 1 { "its negative body" } else { "the negative bodies" }, self.carried.join(", "));
        }
        for l in self.left.iter().chain(&beside).chain(turned.iter().map(|t| &t.1)) {
            said += &format!("; note: {l}");
        }
        if !self.replaying {
            said += &self.new_gaps(&had);
        }
        // the log keeps the name the row got
        let canon = match self.pinned.take() {
            Some(_) if self.comma_used && canon.starts_with("replace ") => format!("{} {COMMA_NAMES}", canon.strip_suffix(COMMA_NAMES).unwrap_or(&canon).trim_end()),
            Some(label) => crate::pairs::with_exact_name(&canon, &label),
            None => canon,
        };
        // asking for the list changes nothing: it is not written down
        if !matches!(cmd.trim(), "list" | "regions") && cmd.split_whitespace().next() != Some("edges") {
            self.log_numbers();
            self.log.push(canon);
        }
        Ok(match defaults.is_empty() {
            true => said,
            false => format!("{said} (by default: {})", defaults.join(", ")),
        })
    }

    // while the lines of a file are run again and a STEP copy is missing, a line that fails (it
    // names a row of that file) is kept in the log and waits: when the copy is back, everything is
    // as it was. Else a failure stays a failure
    fn again(&mut self, done: Result<String, String>) -> Result<String, String> {
        match done {
            Err(e) if self.replaying && !self.missing.is_empty() => {
                self.waiting += 1;
                Ok(format!("waits for the missing STEP file ({e})"))
            }
            other => other,
        }
    }

    /// `step.open` as the log keeps it: the file is read and copied into the store, and the line
    /// names that copy, the kind and the name of the row; and what was filled in
    fn open_line(&mut self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let ctx = self.pair_ctx();
        let norm = crate::pairs::normalize(cmd, &ctx)?.ok_or("step.open")?;
        let t: Vec<String> = crate::pairs::tokens(&norm.pos).iter().map(|w| w.trim_matches('"').to_string()).collect();
        let [_, file, kind, name] = &t[..] else { return Err(String::from("step.open: the line cannot be read")) };
        let import = match self.imports.take(file, self.quality) {
            Ok(i) => i,
            // the row stands without a body (see the arm step.open of apply)
            Err(_) if self.replaying => return Ok((norm.canon, vec![])),
            Err(e) => return Err(e),
        };
        let mut said = vec![];
        let kind = match kind.as_str() {
            "" => {
                let k = if import.single() { "part" } else { "assembly" };
                said.push(format!("as {k}"));
                k
            }
            k => k,
        };
        if kind == "part" && !import.single() {
            return Err(format!("step.open: {} holds {} solids: it opens as an assembly, not as one part", import.file, import.parts.len()));
        }
        let name = match name.is_empty() {
            true => {
                let n = crate::stepin::stem(&import.file).to_string();
                said.push(format!("name {n}"));
                n
            }
            false => crate::stepin::ascii(name),
        };
        let exact = if crate::pairs::has_word(&norm.canon, crate::pairs::EXACT) { " exact_name" } else { "" };
        Ok((format!("step.open file \"{}\" as {kind} name \"{name}\"{exact}", import.stored), said))
    }

    // the rows a STEP file becomes; nothing is changed when it cannot be read
    fn open_step(&mut self, file: &str, kind: &str, name: &str, exact: bool) -> Result<String, String> {
        let home = self.home;
        let node = |name: String, parent, kind, turn, shift| Node { name, parent, kind, shown: true, shift, turn, fixed: None, joined: vec![], folder: true, item: 0, hinge: None };
        let import = match self.imports.take(file, self.quality) {
            Ok(i) => i,
            Err(e) if self.replaying => {
                let name = self.given(name, exact, None);
                let mut d = Doc::new(&name, WORLD, "XY");
                d.missing = Some(e.clone());
                self.missing.push(format!("{name}: {e}"));
                self.nodes.push(node(name, home, Kind::Part(Box::new(d)), ID, [0.0; 3]));
                (self.part, self.open) = (self.nodes.len() - 1, NONE);
                return Ok(e);
            }
            Err(e) => return Err(e),
        };
        let start = self.nodes.len();
        let rows = import.rows(kind == "assembly", name);
        // the parts first: only when every one of them stands is the tree touched
        let mut docs = vec![];
        for p in &import.parts {
            docs.push(Some(Doc::from_file("", p.clone(), self.quality)?));
        }
        // a solid used several times: the first use is the part, the others are its instances
        let mut first: Vec<Option<usize>> = vec![None; docs.len()];
        for (k, r) in rows.iter().enumerate() {
            // the first row has the name of the line; the rows below keep the names of the file
            let name = match k {
                0 => self.given(&r.name, exact, None),
                _ => self.fresh(&r.name),
            };
            let kind = match r.part {
                None => Kind::Assembly,
                Some(p) => match (first[p], docs[p].take()) {
                    (None, Some(mut d)) => {
                        first[p] = Some(start + k);
                        d.name = name.clone();
                        Kind::Part(Box::new(d))
                    }
                    (at, _) => Kind::Instance(at.unwrap_or(start)),
                },
            };
            self.nodes.push(node(name, r.parent.map_or(home, |p| Some(start + p)), kind, r.turn, r.shift));
        }
        if let Some(p) = first.iter().flatten().min() {
            (self.part, self.open) = (*p, NONE);
        }
        let uses = rows.iter().filter(|r| r.part.is_some()).count();
        let faces: usize = import.parts.iter().map(|p| p.part.faces.len()).sum();
        let mut said = format!("{} opened as {}: ", import.file, self.name_of(start));
        said += &match uses {
            1 => format!("1 part, {faces} faces; {}", self.nodes.iter().skip(start).find_map(|n| match &n.kind { Kind::Part(d) => d.part.as_ref()?.read.as_ref().map(|r| r.measures()), _ => None }).unwrap_or_default()),
            n if n == import.parts.len() => format!("{n} parts, {faces} faces, {} rows", rows.len()),
            n => format!("{} parts used {n} times, {faces} faces, {} rows", import.parts.len(), rows.len()),
        };
        Ok(format!("{said}; read in {:.0} ms, drawn in {:.0} ms", import.ms[0], import.ms[1]))
    }

    // takes a node and all that lies in it out of the tree; the numbers of later rows change
    fn delete(&mut self, i: usize) -> Result<String, String> {
        let mut gone = vec![false; self.nodes.len()];
        gone[i] = true;
        for _ in 0..self.nodes.len() {
            for c in 0..self.nodes.len() {
                gone[c] |= self.nodes[c].parent.is_some_and(|p| gone[p]);
                // an instance goes with its part
                gone[c] |= matches!(self.nodes[c].kind, Kind::Instance(s) if gone[s]);
            }
        }
        // a body that other rows still need goes to one of them
        self.hand_over_gone(&gone)?;
        let name = self.nodes[i].name.clone();
        // the new number of every row that stays
        let mut to = vec![usize::MAX; self.nodes.len()];
        let mut next = 0;
        for c in 0..self.nodes.len() {
            if !gone[c] {
                to[c] = next;
                next += 1;
            }
        }
        let old = std::mem::take(&mut self.nodes);
        let (part, open) = (self.part, self.open);
        let lost: Vec<String> = old.iter().enumerate().filter(|(c, _)| gone[*c]).map(|(_, n)| n.name.clone()).collect();
        for (c, mut n) in old.into_iter().enumerate() {
            if !gone[c] {
                n.parent = n.parent.map(|p| to[p]);
                if let Kind::Instance(s) | Kind::Sharer(s) = &mut n.kind {
                    *s = to[*s];
                }
                // a sketch on a face of a part that is gone keeps its place and is free of it
                if let Kind::Part(d) = &mut n.kind {
                    d.face = d.face.take().filter(|f| !lost.contains(&f.part));
                }
                self.nodes.push(n);
            }
        }
        self.home = self.home.filter(|h| !gone[*h]).map(|h| to[h]);
        self.open = if gone.get(open).copied().unwrap_or(true) { NONE } else { to[open] };
        self.part = match gone.get(part).copied().unwrap_or(true) {
            false => to[part],
            // the last part that is left, or none: the scene may be empty
            true => (0..self.nodes.len()).rev().find(|&i| matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Sharer(_)) && !self.is_sketch(i)).map_or(NONE, |i| self.workable(i)),
        };
        // (a negative body is what takes the material away: without it the part is whole again there)
        let whole = self.holes_lost(&lost);
        Ok(format!("{name} deleted{}", if whole.is_empty() { String::new() } else { format!("; whole again there: {}", whole.join(", ")) }))
    }

    /// what a pull takes (`regions <ids>`, `outline 1`, `run 0 5`) as the log keeps it, and what was filled in: the
    /// sketch is the active one, or for make the sketch named after `sketches` (Doc::takes_form)
    fn takes_form(&self, canon: &str) -> Result<(String, Option<String>), String> {
        if crate::doc::takes_in(&canon.split(' ').collect::<Vec<_>>()).is_none() {
            return Ok((canon.to_string(), None));
        }
        let row = match canon.split_once(" sketches ") {
            Some((_, rest)) => self.find(crate::pairs::tokens(rest).first().map(|t| t.trim_matches('"')).unwrap_or(""))?,
            None => self.at(),
        };
        match self.nodes.get(row).map(|n| &n.kind) {
            Some(Kind::Part(d)) => d.takes_form(canon, self.inner_holes),
            _ => Ok((canon.to_string(), None)),
        }
    }

    /// the border of the face the open sketch lies on, read again when the part has another body than before
    /// (Doc::border_in). Not while a pull is only shown: the part has one step more then
    fn face_borders(&mut self) {
        let s = self.open;
        let (true, Some(t), None, true) = (self.sketch_open(), self.tied(s), self.trial, self.shown_only.is_empty()) else { return };
        let (Kind::Part(sk), Some(part)) = (&self.nodes[s].kind, self.doc_at(t)) else { return };
        let frame = frame_for(&self.pose_of(t), &self.pose_of(s), sk.frame());
        let was = sk.border();
        // (a sketch that was moved off its face has no border there any more: the place is a part of the mark)
        let mut mark = part.body_mark();
        mark.0 ^= frame.o.iter().chain(&frame.n).fold(0u64, |h, x| h.rotate_left(7) ^ x.to_bits());
        if was.is_some_and(|b| b.of == mark) {
            return;
        }
        let mut b = part.border_in(&frame);
        b.of = mark;
        if let Kind::Part(sk) = &mut self.nodes[s].kind {
            let _ = sk.set_border(Some(b));
        }
    }

    /// what the pair form needs to know of the project: the default height, the active part
    pub(crate) fn pair_ctx(&self) -> crate::pairs::Ctx {
        crate::pairs::Ctx { height: self.height, part: self.has_part().then(|| format!("\"{}\"", self.nodes[self.part].name)), selected: self.selection.iter().filter(|l| self.nodes.iter().any(|n| &n.name == *l)).map(|l| format!("\"{l}\"")).collect(), inside: false, fillet_tolerance: (!self.replaying).then_some(self.fillet_tolerance) }
    }

    /// every new part gets its palette number, in the order the parts are made: a replay of
    /// the log (open, undo) gives the same numbers again
    fn number_parts(&mut self) {
        for n in &mut self.nodes {
            if let Kind::Part(d) = &mut n.kind {
                if d.tint.is_none() && !d.free {
                    d.tint = Some(self.tints);
                    self.tints += 1;
                }
            }
        }
    }

    fn apply(&mut self, cmd: &str) -> Result<String, String> {
        // (undo runs the lines of the log here, and makes no bodies between them: a line that carried negative bodies along needs
        // the places before it and after it)
        if is_added(cmd) {
            return self.add_again(cmd);
        }
        if crate::built_with::is_line(cmd) {
            return self.number_line(cmd);
        }
        if crate::built_with::is_precision(cmd) {
            return self.precision_line(cmd).map(|x| x.1);
        }
        // (what this line makes and changes is made with the numbers of the script)
        let _numbers = crate::built_with::runs(&self.with);
        let (line, follows) = follow_word(cmd);
        let was_following = self.following;
        if follows {
            self.settle();
            self.following = true;
        }
        let (line, commas) = line.strip_suffix(COMMA_NAMES).filter(|l| l.starts_with("replace ") && l.ends_with(' ')).map_or((line, false), |l| (l.trim_end(), true));
        let were = std::mem::replace(&mut self.commas, commas);
        let (line, active) = active_word(line);
        let (line, hide) = hide_word(&line);
        let was = std::mem::replace(&mut self.hiding, hide);
        let rows = self.nodes.len();
        let done = self.apply_line(&line);
        (self.hiding, self.commas) = (was, were);
        let made = || (rows..self.nodes.len()).rev().find(|&i| matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Sharer(_)) && !self.is_sketch(i));
        if let Some(i) = self.combined_row(&line).or_else(|| made().filter(|_| copies(&line))).filter(|_| active && done.is_ok()) {
            self.part = i;
        }
        if follows {
            self.settle();
            self.following = was_following;
        } else if self.replaying && !self.following {
            self.stood.clear();
        }
        if done.is_ok() {
            self.number_parts();
            self.sync_arrays();
        }
        self.sync_items();
        done
    }

    // the part that a cut, fuse or common changes, as the row that is active when it is activated
    fn combined_row(&self, line: &str) -> Option<usize> {
        if !combines(line) {
            return None;
        }
        self.find(crate::pairs::word_value(line, "row")?.trim_matches('"')).ok().map(|i| self.workable(i))
    }

    fn apply_line(&mut self, cmd: &str) -> Result<String, String> {
        // a line with several rows is run once for every row
        let lines = crate::pairs::split_rows(cmd);
        if lines.len() > 1 {
            let (mut said, word) = (vec![], cmd.split_whitespace().next().unwrap_or(""));
            // which rows are meant is settled before the first of them changes
            let mut meant = vec![];
            for l in &lines {
                let row = crate::pairs::word_value(l, "row").unwrap_or_default();
                meant.push(match self.find(row.trim_matches('"')) {
                    Ok(i) => Some(self.nodes[i].name.clone()),
                    // (a file from before 0.0.60 may delete a row that is not there)
                    Err(e) if self.replaying && word == "delete" && e.contains("there is no row named") => None,
                    Err(e) => return Err(e),
                });
            }
            // a later row may refuse: then the first ones are as they were
            let was = (self.nodes.clone(), self.part, self.open, self.home, self.tints, self.names.clone(), self.counts.clone(), self.items.clone());
            for (l, label) in lines.iter().zip(&meant) {
                // it went with the one before it: its name must not reach another row now
                if word == "delete" && label.as_ref().is_some_and(|n| !self.taken(n)) {
                    continue;
                }
                match self.apply(l) {
                    Ok(m) => said.push(m),
                    // a row that went with the one before it (an assembly and a part in it)
                    Err(e) if word == "delete" && e.contains("there is no row named") => {}
                    Err(e) => {
                        (self.nodes, self.part, self.open, self.home, self.tints, self.names, self.counts, self.items) = was;
                        self.pinned = None;
                        return Err(e);
                    }
                }
            }
            return Ok(said.join("; "));
        }
        if let (line, Some(rows)) = through::row_word(cmd) {
            return self.pull_through(&line, &rows);
        }
        if is_applied(cmd) {
            return self.apply_tools(cmd);
        }
        if is_loft(cmd) {
            return self.loft_run(cmd);
        }
        if is_sweep(cmd) {
            return self.sweep_run(cmd);
        }
        if underlay::is_section(cmd) {
            return self.mesh_run(cmd);
        }
        if recognising::is_recognise(cmd) {
            return self.recognise_run(cmd);
        }
        if sketch_offset::is_offset(cmd) {
            return self.offset_run(cmd);
        }
        if pointing::is_rod(cmd) {
            return self.rod_run(cmd);
        }
        if sketch_text::is_text(cmd) {
            return self.text_run(cmd);
        }
        if shelling::is_shell(cmd) {
            return self.shell_run(cmd);
        }
        // the pair form is read as the text the arms below read
        let ctx = self.pair_ctx();
        let norm = crate::pairs::normalize(cmd, &ctx)?;
        let pos = norm.as_ref().map(|n| n.pos.clone());
        let canon_given = norm.map(|n| n.canon).unwrap_or_else(|| cmd.to_string());
        let cmd_given = cmd;
        let cmd = pos.as_deref().unwrap_or(cmd);
        // words; a text in double quotes is one word (the name of a row)
        let mut words: Vec<String> = vec![];
        let (mut word, mut quoted, mut any) = (String::new(), false, false);
        for c in cmd.chars() {
            match c {
                '"' => (quoted, any) = (!quoted, true),
                c if c.is_whitespace() && !quoted => {
                    if any {
                        words.push(std::mem::take(&mut word));
                    }
                    any = false;
                }
                c => {
                    word.push(c);
                    any = true;
                }
            }
        }
        if any {
            words.push(word);
        }
        let w: Vec<&str> = words.iter().map(String::as_str).collect();
        // what an array places is not moved by itself
        self.member_words(&w)?;
        self.loosen(&w, &canon_given);
        let given: Option<String> = w.get(1..).filter(|r| !r.is_empty()).map(|r| r.join(" "));
        // the line says: this name and no other
        let exact = crate::pairs::has_word(&canon_given, crate::pairs::EXACT);
        let place = match self.home {
            Some(h) => format!("in {}", self.nodes[h].name),
            None => String::from("at the root"),
        };
        match w.first().copied() {
            // make <height> [angle <deg>] ["<sketch>" ...]: every separate outline of the sketch (the open one, or the
            // rows named) becomes a part of its own (see `pull`); the sketch stays as it is and has no tie to the parts
            Some("make") => {
                let h: f64 = w.get(1).and_then(|s| s.replace(',', ".").parse().ok()).filter(|h: &f64| h.is_finite()).filter(|h| crate::doc::Stand::read(&w[2..]).map_or(true, |s| s.0.span(*h) != 0.0)).ok_or("make needs a height in mm (below 0: to the other side): make 20")?;
                let (stand, n) = crate::doc::Stand::read(&w[2..])?;
                let (mut at, mut angle, mut take) = (2 + n, 0.0, None);
                if w.get(at) == Some(&"angle") {
                    angle = w.get(at + 1).and_then(|s| s.replace(',', ".").parse().ok()).ok_or("angle needs degrees")?;
                    at += 2;
                }
                // regions <ids>, outline <n>, run <lines>: only these of the sketch (one sketch only)
                if w.get(at).is_some_and(|x| crate::doc::TAKES.contains(x)) {
                    let (t, n) = crate::doc::read_takes(&w[at..])?;
                    take = Some(t);
                    at += n;
                }
                let mut rows = vec![];
                for word in &w[at.min(w.len())..] {
                    rows.push(self.owner(self.find(word)?));
                }
                if take.is_some() && rows.len() > 1 {
                    return Err(String::from("make: regions, outlines and lines are numbered in each sketch of their own: name one sketch with them, not several"));
                }
                if rows.is_empty() {
                    if !self.sketch_open() {
                        return Err(String::from("no sketch is open to make parts of: draw one, open one (activate row \"Sketch.1\") or name it (make height 20 sketches \"Sketch.1\")"));
                    }
                    rows.push(self.open);
                }
                // all bodies first: only when every one of them stands is the tree touched
                let mut empty = self.empty_part();
                let mut made = vec![];
                for &row in &rows {
                    let world = self.pose_of(row);
                    let sk = match &self.nodes[row].kind {
                        Kind::Part(d) if d.free => {
                            let mut sk = d.clone();
                            sk.cancel_preview();
                            sk
                        }
                        _ => return Err(format!("{} is not a sketch", self.nodes[row].name)),
                    };
                    let islands = match &take {
                        Some(t) => sk.take_pieces(t)?,
                        None => sk.islands(),
                    };
                    if islands.is_empty() {
                        let why = sk.no_outline().map_or(String::new(), |w| format!(": {w}, and such a thing makes no outline (aux line N off makes it real again)"));
                        let there = sk.enclosed().map_or(String::new(), |t| format!(": {t}"));
                        return Err(format!("{} has no closed outline to pull{why}{there}", self.nodes[row].name));
                    }
                    // one outline: the part keeps the sketch as it is now, with its sizes and marks
                    let whole = take.is_none() && islands.len() == 1 && !sk.has_profile();
                    for (outer, holes) in islands {
                        let to = empty.take();
                        let (name, pose) = match to {
                            Some(t) => (self.nodes[t].name.clone(), self.pose_of(t)),
                            None => (self.numbered("Part", &[]), world),
                        };
                        let frame = frame_for(&pose, &world, sk.frame());
                        let pull = |mut doc: Doc, regions: String| -> Result<Doc, String> {
                            doc.run(&if angle == 0.0 { format!("extrude height {h}{}{regions}", stand.words()) } else { format!("extrude height {h}{} angle {angle}{regions}", stand.words()) }).map_err(|e| format!("{name}: {e}"))?;
                            Ok(doc)
                        };
                        let fresh = |cmds: &[String]| -> Result<Doc, String> {
                            let mut doc = Doc::new(&name, frame, &sk.plane_name());
                            (doc.default_height, doc.quality) = (self.height, self.quality);
                            for c in cmds.iter().chain(&sk.mark_lines()) {
                                doc.run(c)?;
                            }
                            Ok(doc)
                        };
                        let doc = match whole {
                            true => pull(sk.snapshot(&name, frame), String::new())?,
                            false => {
                                // lines and arcs: the part gets the lines and the whole circles, and
                                // its extrude takes the regions that lie in the piece
                                let (cmds, choose) = crate::doc::region_sketch(&outer, &holes);
                                let old = fresh(&cmds).and_then(|doc| {
                                    let regions = if choose { format!(" regions {}", doc.regions_at_inside(&outer, &holes)) } else { String::new() };
                                    pull(doc, regions)
                                });
                                match old {
                                    // (whole circles that cross each other many times, as in the letters of a text: the outline as it is)
                                    Err(e) if choose => fresh(&sketch_text::as_they_are(&outer, &holes)).and_then(|doc| pull(doc, String::new())).map_err(|_| e)?,
                                    d => d?,
                                }
                            }
                        };
                        made.push((to, doc, world));
                    }
                }
                // one body: its measures, like every other pull says them
                let facts = match &made[..] {
                    [(_, d, _)] => d.part.as_ref().map_or(String::new(), |p| format!(": body: {}{}", p.about(), d.closed_words())),
                    _ => String::new(),
                };
                rows.iter().for_each(|&r| self.nodes[r].folder = false);
                let filled = made.iter().any(|m| m.0.is_some());
                let names: Vec<String> = made.into_iter().map(|(to, doc, world)| self.seat(to, doc, world)).collect();
                Ok(match (filled, names.len()) {
                    (true, 1) => format!("{}{facts}; the sketch stays as it is and is free of it", names[0]),
                    (true, n) => format!("{} has its body now, {} new part{}: {}; the sketch stays as it is and is free of them", names[0], n - 1, if n == 2 { "" } else { "s" }, names[1..].join(", ")),
                    (_, 1) => format!("new part {}{facts}; the sketch stays as it is and is free of it", names[0]),
                    (_, n) => format!("{n} new part{}: {}; the sketch stays as it is and is free of them", if n == 1 { "" } else { "s" }, names.join(", ")),
                })
            }
            // a sketch is an object of its own and IS its plane: at the origin (xy, xz, yz), on a
            // plane of the world given by numbers, or on a face of the active part. It lies at the
            // root and is the open one
            Some("sketch") => {
                let name = match crate::pairs::word_value(&canon_given, "name") {
                    Some(n) => self.given(&n, exact, None),
                    None => self.numbered("Sketch", &[]),
                };
                let (mut doc, (turn, shift), said) = match w.get(1).copied() {
                    Some(op @ ("add" | "cut")) => {
                        if !self.has_part() {
                            return Err(format!("sketch {op} needs a part with a flat face: make one, or activate it"));
                        }
                        // the part says where its face lies; the sketch stands where the part stands
                        let mut part = self.part_doc().clone();
                        part.cancel_preview();
                        part.run(&crate::pairs::without_name(&canon_given))?;
                        let label = self.nodes[self.part].name.clone();
                        let doc = part.as_sketch_on(&name, &label);
                        let on = doc.plane_name();
                        (doc, self.pose_of(self.part), format!("new sketch {name} on {on}: a pull {} {label}", if op == "add" { "adds to" } else { "cuts into" }))
                    }
                    Some("plane") => {
                        let v: Vec<f64> = w.iter().skip(2).take(12).filter_map(|s| s.parse().ok()).collect();
                        if v.len() != 12 {
                            return Err(String::from("sketch needs 12 numbers: origin, U, V, N"));
                        }
                        if !self.replaying && [&v[3..6], &v[6..9], &v[9..12]].iter().any(|d| d.iter().map(|x| x * x).sum::<f64>() < num!(square.zero.sheet_app)) {
                            return Err(String::from("sketch: the normal (or an axis) of the plane has no length: normal 0 0 1 looks up"));
                        }
                        let frame = Frame { o: [v[0], v[1], v[2]], u: [v[3], v[4], v[5]], v: [v[6], v[7], v[8]], n: [v[9], v[10], v[11]] };
                        (Doc::new(&name, frame, "a plane of its own"), (ID, [0.0; 3]), format!("new sketch {name} on a plane of its own through {} {} {}", v[0], v[1], v[2]))
                    }
                    word => {
                        let (frame, on) = world_plane(word.unwrap_or("xy"), self.up).ok_or("sketch needs xy, xz, yz, a plane (origin ... normal ...) or a face (add on 1 face top)")?;
                        (Doc::new(&name, frame, on), (ID, [0.0; 3]), format!("new sketch {name} on {on}"))
                    }
                };
                (doc.default_height, doc.quality, doc.free) = (self.height, self.quality, true);
                if crate::pairs::word_value(&canon_given, crate::pairs::ORIGIN_LINES).as_deref() == Some("on") {
                    doc.put_origin_lines();
                }
                self.nodes.push(Node { name, parent: None, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                self.open = self.nodes.len() - 1;
                Ok(said)
            }
            // other words for a part, another part in the place of one (parts.rs)
            Some("part") if canon_given.starts_with("part set ") => self.part_set(&canon_given),
            Some("replace") => self.replace_run(&canon_given),
            // an empty part; it is the active one, and the next body goes into it
            Some("part") => {
                let name = match given {
                    Some(g) => self.given(&g, exact, None),
                    None => self.numbered("Part", &[]),
                };
                let mut doc = Doc::new(&name, WORLD, "XY");
                (doc.default_height, doc.quality) = (self.height, self.quality);
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(Box::new(doc)), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                (self.part, self.open) = (self.nodes.len() - 1, NONE);
                Ok(format!("new part {name} {place}, empty: the next body pulled from a sketch goes into it"))
            }
            // a part of a library of standard parts, all its numbers written out (the library
            // of the add-on read the command and builds the body: addons/library.rs)
            Some("library.part") => {
                // the name of the standard itself is numbered like every name the program
                // gives: Bolt M8x30.1, Bolt M8x30.2
                self.library_part(&w[1..], &canon_given, exact, &place)
            }
            // a bar of a standard profile with its section written out (addons/profiles/bar.rs)
            Some("profiles.bar") => {
                let (doc, material, says) = crate::addons::profiles::bar::make(&w[1..], self.height, self.quality, |label, wish| match wish {
                    Some(n) => self.given(&n, exact, None),
                    None => self.made_name(label),
                })?;
                let name = doc.name.clone();
                let volume = doc.part.as_ref().map_or(0.0, |p| p.volume);
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(Box::new(doc)), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                (self.part, self.open) = (self.nodes.len() - 1, NONE);
                let article = self.part_doc().bar.as_ref().map(|b| b.article.clone()).filter(|a| !a.is_empty());
                self.give_words(self.part, Words { material, article, ..Words::default() });
                Ok(format!("new stock part {name} {place}: {volume:.3} mm3; {says}"))
            }
            // a vase: an ordinary part that keeps the numbers it was made from (addons/vase/mod.rs)
            Some("vase.make") => {
                let ask = crate::addons::vase::Ask::of(&canon_given)?;
                let (drawn, world) = self.vase_stand(ask.sketch())?;
                let kept = crate::addons::vase::Kept::new(&ask, drawn)?;
                let built = crate::addons::vase::build(&kept, self.quality)?;
                let kept = crate::addons::vase::Kept { apart: built.apart.clone(), ..kept };
                let mut doc = Doc::from_vase("Vase", kept.clone(), built.read.clone(), self.quality)?;
                doc.default_height = self.height;
                doc.name = match crate::pairs::word_value(&canon_given, "name") {
                    Some(n) => self.given(n.trim_matches('"'), exact, None),
                    None => self.numbered("Vase", &[]),
                };
                let name = self.seat(None, doc, world);
                self.open = NONE;
                Ok(format!("new part {name} {place}: {}; {}", crate::addons::vase::says(&kept, &built), crate::addons::vase::stands(&name, crate::addons::vase::panel::axis_of(&world), self.up)))
            }
            // vase.change "<row>": other numbers; place, name, colour, material and later steps stay
            Some("vase.change") => {
                let ask = crate::addons::vase::Ask::of(&canon_given)?;
                let i = self.owner(self.row(&w, 1)?);
                let name = self.nodes[i].name.clone();
                let drawn = if ask.sketch() { self.vase_stand(true)?.0 } else { None };
                let Kind::Part(d) = &self.nodes[i].kind else { return Err(format!("{name} is no vase")) };
                let old = d.vase.clone().ok_or(format!("{name} is no vase (vase.make makes one)"))?;
                let kept = old.with(&ask, drawn)?;
                let built = crate::addons::vase::build(&kept, self.quality)?;
                let kept = crate::addons::vase::Kept { apart: built.apart.clone(), ..kept };
                let mut new = d.clone();
                new.set_vase(kept.clone(), built.read.clone()).map_err(|e| format!("a later step of {name} does not fit the new vase: {e}. Nothing is changed"))?;
                self.did_it(Some(d), &new).map_err(|e| format!("a later step of {name} does not fit the new vase: {e}"))?;
                let more = if new.sketches().0.len() > 1 || !new.combined.is_empty() { " (the vase itself, before its later steps and cuts)" } else { "" };
                self.nodes[i].kind = Kind::Part(new);
                Ok(format!("{name}{more}: {}", crate::addons::vase::says(&kept, &built)))
            }
            // gears: ordinary parts that keep the numbers they were made from (addons/gears/mod.rs)
            Some("gears.make" | "gears.pair") => {
                let (made, said) = crate::addons::gears::build_line(&canon_given, self.quality)?;
                let world = self.vase_stand(false)?.1;
                let mut says = vec![];
                for (kept, built, turn, x) in made {
                    let mut doc = Doc::from_gear("Gear", kept.clone(), built.read.clone(), self.quality)?;
                    doc.default_height = self.height;
                    doc.name = match crate::pairs::word_value(&canon_given, "name") {
                        Some(n) => self.given(n.trim_matches('"'), exact, None),
                        None => self.numbered("Gear", &[]),
                    };
                    let (s, c) = turn.sin_cos();
                    let to = apply(&world.0, [x, 0.0, 0.0]);
                    let at = (mul(&world.0, &[[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]]), [0, 1, 2].map(|i| to[i] + world.1[i]));
                    let name = self.seat(None, doc, at);
                    says.push(format!("new part {name} {place}: {}", crate::addons::gears::says(&kept, &built)));
                }
                self.open = NONE;
                Ok(format!("{}{said}", says.join("; ")))
            }
            // gears.change "<row>": other numbers, teeth off or on; place, name, colour, material and later steps stay
            Some("gears.change") => {
                let i = self.owner(self.row(&w, 1)?);
                let name = self.nodes[i].name.clone();
                let Kind::Part(d) = &self.nodes[i].kind else { return Err(format!("{name} is no gear")) };
                let old = d.gear.clone().ok_or(format!("{name} is no gear (gears.make makes one)"))?;
                let (kept, built, cut) = crate::addons::gears::changed_line(&old, &canon_given, self.quality)?;
                let mut new = d.clone();
                let laid = new.set_gear(kept.clone(), built.read.clone());
                if !cut && d.gear_clear() && !new.gear_clear() {
                    return Err(crate::addons::gears::reaches(&name, &built));
                }
                laid.map_err(|e| format!("a later step of {name} does not fit the new gear: {e}. Nothing is changed"))?;
                self.did_it(Some(d), &new).map_err(|e| format!("a later step of {name} does not fit the new gear: {e}"))?;
                let more = if new.sketches().0.len() > 1 || !new.combined.is_empty() { " (the gear itself, before its later steps and cuts)" } else { "" };
                self.nodes[i].kind = Kind::Part(new);
                Ok(format!("{name}{more}: {}", crate::addons::gears::says(&kept, &built)))
            }
            // mirror xy | xz | yz | off ["<row>"]: the part becomes its mirror image in that
            // plane of the world (copy the part first to get a left and a right one)
            Some("mirror") => {
                let normal = match w.get(1).copied() {
                    Some("xy") => Some([0.0, 0.0, 1.0]),
                    Some("xz") => Some([0.0, 1.0, 0.0]),
                    Some("yz") => Some([1.0, 0.0, 0.0]),
                    Some("off") => None,
                    _ => return Err(String::from("mirror needs xy, xz, yz or off")),
                };
                let row = match w.get(2) {
                    Some(word) => self.find(word)?,
                    None if self.has_part() => self.part,
                    None => return Err(String::from("there is no part to mirror")),
                };
                if let (Some(normal), Some(&"copy")) = (normal, w.get(3)) {
                    return self.mirrored_copy(row, w[1], normal);
                }
                let Kind::Part(d) = &self.nodes[row].kind else {
                    return Err(format!("{} is not a part of its own (mirror the part an instance shows, or make a mirrored copy beside it: the word copy at the end)", self.nodes[row].name));
                };
                let name = self.nodes[row].name.clone();
                let Some(normal) = normal else {
                    let Kind::Part(d) = &mut self.nodes[row].kind else { return Err(String::from("not a part")) };
                    d.set_mirror(None)?;
                    return Ok(format!("{name} is as its sketches make it again"));
                };
                if d.mirror.is_some() {
                    return Err(format!("{name} is a mirror image already: mirror off first"));
                }
                let base = d.base().ok_or("mirror needs a body")?;
                // the plane of the world in the coordinates the body is built in
                let (t, s) = self.pose_of(row);
                let inv = back(&t);
                let local = |q: [f64; 3]| apply(&inv, [q[0] - s[0], q[1] - s[1], q[2] - s[2]]);
                let in_base = |q: [f64; 3]| {
                    let r = [q[0] - base.o[0], q[1] - base.o[1], q[2] - base.o[2]];
                    let dot = |a: [f64; 3]| a[0] * r[0] + a[1] * r[1] + a[2] * r[2];
                    [dot(base.u), dot(base.v), dot(base.n)]
                };
                let at = in_base(local([0.0; 3]));
                let tip = in_base(local(normal));
                let n = [tip[0] - at[0], tip[1] - at[1], tip[2] - at[2]];
                let Kind::Part(d) = &mut self.nodes[row].kind else { return Err(String::from("not a part")) };
                d.set_mirror(Some((at, n)))?;
                Ok(format!("{name} is its mirror image in the plane {} of the world now", w[1].to_uppercase()))
            }
            // lay xy | xz | yz ["<row>"]: the sketch (or the part with all that was made of
            // its first sketch) is put onto that plane of the world, as if turned by 90
            // degrees: its lines keep their numbers
            Some("lay") => {
                let (frame, word) = w.get(1).and_then(|p| world_plane(p, self.up)).ok_or("lay needs xy, xz or yz")?;
                let row = match w.get(2) {
                    Some(word) => self.owner(self.find(word)?),
                    None if self.at() < self.nodes.len() => self.at(),
                    None => return Err(String::from("there is no sketch to lay")),
                };
                let above = self.above(row);
                let node = &mut self.nodes[row];
                let Kind::Part(d) = &mut node.kind else { return Err(format!("{} is not a sketch or a part", node.name)) };
                if !d.free && d.empty() {
                    return Err(format!("{} is empty: make a sketch on that plane (sketch {}) and pull it", node.name, w[1]));
                }
                d.lay(frame, word)?;
                if d.free {
                    // a sketch is its plane: it lies on that plane of the world, wherever it was
                    d.face = None;
                    (node.turn, node.shift) = seen_from(&above, &(ID, [0.0; 3]));
                }
                Ok(format!("{} lies on {word} now", node.name))
            }
            // up y | up z: which axis points up: for the export and for the planes XZ and YZ of
            // new sketches
            Some("up") => {
                let up = match w.get(1).copied() {
                    Some("y") => 'y',
                    Some("z") => 'z',
                    _ => return Err(String::from("up needs y or z")),
                };
                self.up = up;
                Ok(format!("{} points up: for the export and for the planes XZ and YZ of new sketches; what is drawn stays where it is", up.to_ascii_uppercase()))
            }
            Some("assembly") => {
                let name = match given {
                    Some(g) => self.given(&g, exact, None),
                    None => self.numbered("Assembly", &[]),
                };
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Assembly, shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                self.home = Some(self.nodes.len() - 1);
                Ok(format!("new assembly {name} {place}; new parts go into it"))
            }
            Some("pick") => {
                if w.get(1) == Some(&"root") {
                    self.home = None;
                    return Ok(String::from("new parts go to the root"));
                }
                let i = self.row(&w, 1)?;
                let name = self.nodes[i].name.clone();
                match self.nodes[i].kind {
                    Kind::Part(_) if self.is_sketch(i) => {
                        self.open = i;
                        Ok(format!("{name} is open: what is drawn goes into it"))
                    }
                    Kind::Part(_) => {
                        (self.part, self.open) = (i, NONE);
                        Ok(format!("working on {name}"))
                    }
                    Kind::Mesh(_) => Err(format!("{name} is a mesh for reference: it cannot be worked on, a sketch or a part can (mesh.section draws where the plane of a sketch cuts it)")),
                    Kind::Assembly => {
                        self.home = Some(i);
                        Ok(format!("new parts go into {name}"))
                    }
                    Kind::Array(ref a) => {
                        let line = format!("activate row \"{}\"", a.source);
                        self.apply_line(&line)
                    }
                    Kind::Instance(_) | Kind::Sharer(_) if w.get(2) == Some(&AS_INSTANCE) => Ok(self.activate_place(i)),
                    Kind::Instance(_) | Kind::Sharer(_) => {
                        let s = self.workable(i);
                        (self.part, self.open) = (s, NONE);
                        Ok(match (s == i, self.nodes[i].kind.clone()) {
                            (true, _) => format!("working on {name}"),
                            (_, Kind::Sharer(_)) => format!("working on {}, which carries the model of {name}: a change of it changes every part on that model", self.nodes[s].name),
                            _ => format!("working on {}, the part of the instance {name}", self.nodes[s].name),
                        })
                    }
                }
            }
            Some("rename") => {
                let i = self.row(&w, 1)?;
                let name: String = w.get(2..).filter(|r| !r.is_empty()).map(|r| r.join(" ")).ok_or("rename: the new name is missing")?;
                let old_label = std::mem::take(&mut self.nodes[i].name);
                self.names.remove(&old_label);
                let name = self.given(&name, exact, Some(&old_label));
                self.nodes[i].name = old_label;
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    d.name = name.clone();
                }
                let old = self.nodes[i].name.clone();
                // rows tied to this one by marks follow the new name
                for n in &mut self.nodes {
                    if let Some(f) = n.fixed.as_mut().filter(|f| f.0 == old) {
                        f.0 = name.clone();
                    }
                    for j in n.joined.iter_mut().filter(|j| j.1 == old) {
                        j.1 = name.clone();
                    }
                    if let Kind::Part(d) = &mut n.kind {
                        for c in d.combined.iter_mut().filter(|c| c.1 == old) {
                            c.1 = name.clone();
                        }
                        if let Some(f) = d.face.as_mut().filter(|f| f.part == old) {
                            f.part = name.clone();
                        }
                    }
                }
                self.nodes[i].name = name.clone();
                self.hands.relabelled(&old, &name);
                self.arrays_renamed(&old, &name);
                self.bores_renamed(&old, &name);
                Ok(format!("renamed to {name}"))
            }
            Some("place") => {
                let d: Vec<f64> = w.iter().skip(1).take(3).filter_map(|s| s.parse().ok()).collect();
                let rows: Vec<usize> = w.iter().skip(4).map(|s| self.find(s)).collect::<Result<_, _>>()?;
                if d.len() != 3 || rows.is_empty() || d.iter().any(|v| !v.is_finite()) {
                    return Err(String::from("place needs dx dy dz and then the rows to move"));
                }
                self.nudge(&rows, [d[0], d[1], d[2]]);
                Ok(format!("{} moved by {} {} {} mm", if rows.len() == 1 { self.nodes[rows[0]].name.clone() } else { format!("{} things", rows.len()) }, d[0], d[1], d[2]))
            }
            Some("turn") => {
                let axis = ["x", "y", "z"].iter().position(|a| w.get(1) == Some(a));
                let v: Vec<f64> = w.iter().skip(2).take(4).filter_map(|s| s.parse().ok()).collect();
                let rows: Vec<usize> = w.iter().skip(6).map(|s| self.find(s)).collect::<Result<_, _>>()?;
                let (Some(axis), true) = (axis, v.len() == 4 && !rows.is_empty() && v.iter().all(|x| x.is_finite())) else {
                    return Err(String::from("turn needs x, y or z, the degrees, the point cx cy cz and then the rows"));
                };
                self.spin(&rows, axis, v[0], [v[1], v[2], v[3]]);
                Ok(format!("{} turned by {} degrees around {}", if rows.len() == 1 { self.nodes[rows[0]].name.clone() } else { format!("{} things", rows.len()) }, v[0], ["X", "Y", "Z"][axis]))
            }
            Some("copy") | Some("instance") => {
                let i = self.row(&w, 1)?;
                let src = self.leader(i);
                if w[0] == "copy" && src == i {
                    let ask = crate::pairs::copy_ask(&canon_given).ok_or("copy row \"<row>\"")?;
                    return self.copy(i, &ask);
                }
                let (parent, shift, turn) = (self.nodes[i].parent, self.nodes[i].shift, self.nodes[i].turn);
                let base = self.nodes[src].name.clone();
                if self.is_sketch(src) {
                    return Err(format!("{base} is a sketch: it has no instances, copy it"));
                }
                if matches!(self.nodes[src].kind, Kind::Mesh(_)) {
                    return Err(format!("{base} is a mesh for reference, no part: it has no instances (copy row \"{base}\" shows it once more)"));
                }
                if matches!(self.nodes[src].kind, Kind::Array(_)) {
                    return Err(format!("{base} is an array: it has no instances. Repeat it (array row \"{base}\" ... gives a grid) or copy it (copy row \"{base}\")"));
                }
                if matches!(self.nodes[src].kind, Kind::Assembly) {
                    return Err(format!("{base} is an assembly: only a part has instances for now. The nearest thing: copy row \"{base}\" parts instances (a new assembly in which every part is an instance: a change of a part shows in both, a row that is added to one later does not)"));
                }
                let (plain, under) = self.split(src);
                let name = self.numbered(&plain, &under);
                self.nodes.push(Node { name: name.clone(), parent, kind: Kind::Instance(src), shown: true, shift, turn, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                Ok(format!("{name} is an instance of {base}: the same part once more, it lies on the first until it is moved"))
            }
            // an instance becomes a part of its own (through.rs)
            Some("own") => {
                let i = self.row(&w, 1)?;
                let wish = crate::pairs::word_value(&canon_given, "name").map(|n| n.trim_matches('"').to_string());
                self.own(i, crate::pairs::has_word(&canon_given, "sketches"), wish, exact)
            }
            Some(kind @ ("material" | "color" | "standard" | "threadform")) => {
                // a property of a part: the row named (the active part by default); the part
                // itself reads the command without its row
                let row = crate::pairs::word_value(&canon_given, "row").ok_or("there is no part: make one first (part)")?;
                let i = self.owner(self.find(row.trim_matches('"'))?);
                let line = crate::pairs::without_row(&canon_given);
                if matches!(kind, "material" | "color") {
                    return self.words_of_row(kind, &canon_given);
                }
                match &mut self.nodes[i].kind {
                    Kind::Part(d) => d.run(&line),
                    _ => Err(format!("{kind}: {} is not a part", self.nodes[i].name)),
                }
            }
            Some("step.open") => match &w[1..] {
                [file, kind, name] => self.open_step(file, kind, name, exact),
                _ => Err(String::from("step.open file \"<path>\"")),
            },
            Some("stl.open") => match &w[1..] {
                [file, name, scale] => self.open_mesh(file, name, scale.parse().unwrap_or(1.0), exact),
                _ => Err(String::from("stl.open file \"<path>\"")),
            },
            Some("list") => Ok(self.list()),
            // the regions of the open sketch of the active part: a question, nothing changes
            Some("regions") => match &self.nodes.get(self.at()).map(|n| &n.kind) {
                Some(Kind::Part(d)) => Ok(d.takes_list()),
                _ => Err(String::from("regions: there is no sketch (draw one first)")),
            },
            // the edges of the active part: a question, nothing changes
            Some("edges") => match self.has_part() {
                true => self.part_doc().edges_list(cmd_given.trim().strip_prefix("edges").unwrap_or("")),
                false => Err(String::from("edges: there is no part (draw a sketch and pull it)")),
            },
            Some("flat") => {
                let i = self.row(&w, 1)?;
                let src = self.owner(i);
                let flat = match &self.nodes[src].kind {
                    Kind::Part(d) => d.part.as_ref().and_then(|p| p.flat.clone()),
                    _ => None,
                };
                // a tray: flat "<row>" [gap <mm>]
                let tray = match &self.nodes[src].kind {
                    Kind::Part(d) => {
                        let gap = match w.iter().position(|x| *x == "gap") {
                            Some(g) => w.get(g + 1).and_then(|s| s.replace(',', ".").parse::<f64>().ok()).filter(|g| (0.0..=50.0).contains(g)).ok_or("gap needs a width in mm, 0 to 50")?,
                            None => 0.0,
                        };
                        d.tray_flat(gap).map(|t| t.map(|t| (t, gap)))
                    }
                    _ => None,
                };
                if let Some(made) = tray {
                    let ((outline, lines, sheet, size), gap) = made?;
                    let name = self.flat_name(src);
                    let mut doc = Doc::new(&name, WORLD, "XY");
                    (doc.default_height, doc.quality) = (self.height, self.quality);
                    let points: Vec<String> = outline.iter().map(|q| format!("{} {}", q[0], q[1])).collect();
                    doc.run(&format!("poly points {}", points.join(" ")))?;
                    for (at, dir) in &lines {
                        doc.run(&format!("aux at {} {} dir {} {}", at[0], at[1], dir[0], dir[1]))?;
                    }
                    doc.run(&format!("sheet.plate thickness {} radius {} k {}", sheet.t, sheet.r, sheet.k))?;
                    let (lo, hi) = outline.iter().fold(([f64::MAX; 2], [f64::MIN; 2]), |m, q| ([m.0[0].min(q[0]), m.0[1].min(q[1])], [m.1[0].max(q[0]), m.1[1].max(q[1])]));
                    let (mid, reach) = self.placed.get(i).and_then(|p| p.as_ref()).map_or(([0.0; 3], 0.0), |p| (p.middle, p.reach));
                    let shift = [mid[0] + reach + 10.0 - lo[0], mid[1] - size[1] / 2.0, mid[2]];
                    let volume = doc.part.as_ref().map_or(0.0, |p| p.volume);
                    self.nodes.push(Node { name: name.clone(), parent: None, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn: ID, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                    if matches!(&self.nodes[src].kind, Kind::Part(d) if d.has_flanges()) {
                        return Ok(format!("{name}: the flat blank, {:.3} x {:.3} mm, {} corners in its outline, {} bend lines, {:.3} mm3; order of bending {}", size[0], size[1], outline.len(), lines.len(), volume, match &self.nodes[src].kind {
                            Kind::Part(d) => crate::addons::sheet::flange::order_words(d.flanges_kept().0),
                            _ => String::new(),
                        }));
                    }
                    return Ok(format!("{name}: the flat blank of the tray, {:.3} x {:.3} mm, {} corners in its outline, {:.3} mm3; the walls stand {gap} mm apart at the corners when folded; the corner cut-outs are curved where they cross a bend (drawn as short lines); helper lines: the middle of every bend", hi[0] - lo[0], hi[1] - lo[1], outline.len(), volume));
                }
                let Some(f) = flat else {
                    return Err(String::from("only a bent sheet made from an open chain of lines, or a tray, has a flat pattern for now"));
                };
                let name = self.flat_name(src);
                // a part of its own on the world plane: a rectangle, the developed length by
                // the pulled length, as thick as the sheet, with a helper line on every bend
                let mut doc = Doc::new(&name, WORLD, "XY");
                (doc.default_height, doc.quality) = (self.height, self.quality);
                doc.run(&format!("rect from 0 0 to {} {}", f.width, f.length))?;
                for (at, _) in &f.bends {
                    doc.run(&format!("aux at {at} 0 dir 0 1"))?;
                }
                doc.run(&format!("sheet.plate thickness {} radius {} k {}", f.sheet.t, f.sheet.r, f.sheet.k))?;
                let (mid, reach) = self.placed.get(i).and_then(|p| p.as_ref()).map_or(([0.0; 3], 0.0), |p| (p.middle, p.reach));
                let shift = [mid[0] + reach + 10.0, mid[1] - f.length / 2.0, mid[2]];
                self.nodes.push(Node { name: name.clone(), parent: None, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn: ID, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                let lines: Vec<String> = f.bends.iter().map(|(at, deg)| format!("{:.2} ({:.0} deg)", at, deg)).collect();
                Ok(format!(
                    "{name}: {:.2} x {:.2} mm, {} thick; bend lines at {}. It is a part of its own: it does not follow later changes of the bent part",
                    f.width,
                    f.length,
                    f.sheet.t,
                    if lines.is_empty() { String::from("none") } else { lines.join(", ") }
                ))
            }
            // (tools_many.rs) cut "<part>" by "<tool>" | fuse "<part>" with "<tool>" | common "<part>" with "<tool>"
            // | combine "<part>" off: the body of the part is changed by the body of another
            // part where that one stands; the other part stays as it is
            Some(kind @ ("cut" | "fuse" | "common")) => self.combine_run(kind, &w),
            Some("combine") => {
                let i = self.row(&w, 1)?;
                let i = self.owner(i);
                if w.get(2) != Some(&"off") {
                    return Err(String::from("combine row \"<part>\" takes back every cut, fuse and common of that part"));
                }
                let mut tools = vec![];
                if let Kind::Part(d) = &mut self.nodes[i].kind {
                    tools = d.combined.drain(..).map(|c| c.1).collect();
                }
                Ok(format!("{} is itself again; free of it: {}", self.nodes[i].name, if tools.is_empty() { String::from("nothing") } else { tools.join(", ") }))
            }
            // fix "<row>" on "<part>" <mark> [flip] | fix "<row>" off
            Some("fix") => {
                let i = self.row(&w, 1)?;
                if w.get(2) == Some(&"off") {
                    self.nodes[i].fixed = None;
                    return Ok(format!("{} is free again; it stays where it is", self.nodes[i].name));
                }
                if w.get(2) != Some(&"on") || w.len() < 5 {
                    return Err(String::from("fix row \"<row>\" on \"<part>\" mark <mark> [flip]   or   fix row \"<row>\" off"));
                }
                let flip = w.last() == Some(&"flip") && w.len() > 5;
                let mark = w[4..w.len() - flip as usize].join(" ");
                let part = self.nodes[self.find(w[3])?].name.clone();
                self.mark_in_space(&part, &mark)?;
                self.nodes[i].fixed = Some((part.clone(), mark.clone(), flip));
                Ok(format!("{} is fixed to mark {mark} of {part}: its origin lies on the mark, its Z along the normal of that sketch{}; it follows the part", self.nodes[i].name, if flip { " (the other way)" } else { "" }))
            }
            // join "<part>" <mark> to "<other part>" <mark> | join "<part>" off
            Some("join") => {
                let i = self.row(&w, 1)?;
                if w.get(2) == Some(&"off") {
                    self.nodes[i].joined.clear();
                    return Ok(format!("{} is not joined any more; it stays where it is", self.nodes[i].name));
                }
                let to = w.iter().position(|x| *x == "to").filter(|t| *t >= 3 && w.len() >= t + 3).ok_or("join row \"<part>\" mark <mark> to \"<other part>\" to_mark <mark>   or   join row \"<part>\" off")?;
                let own = w[2..to].join(" ");
                let other = self.nodes[self.find(w[to + 1])?].name.clone();
                let theirs = w[to + 2..].join(" ");
                let name = self.nodes[i].name.clone();
                if other == name {
                    return Err(String::from("a part cannot be joined to itself"));
                }
                self.mark_in_space(&name, &own)?;
                self.mark_in_space(&other, &theirs)?;
                self.nodes[i].joined.push((own.clone(), other.clone(), theirs.clone()));
                Ok(match self.nodes[i].joined.len() {
                    1 => format!("{name} is joined to {other}: it is moved so that its mark {own} lies on the line through mark {theirs} square to that sketch (the axis of a bolt there), and follows {other}; along that line it keeps its place"),
                    n => format!("{name}: pair {n} of marks is checked against the place the first pair gives (the part is not turned)"),
                })
            }
            // box "<part>" base <face> ...: a sheet-metal box of the outer size of a block
            Some("box") => crate::addons::sheet::boxwrap::run(self, &w),
            Some("delete") => {
                let i = self.row(&w, 1)?;
                self.delete_row(i, crate::pairs::has_word(&canon_given, "apart"))
            }
            // one thing in many places, and bodies that take material away (repeats.rs)
            Some("array") | Some("hinge") => self.array_run(&canon_given),
            Some("negative") => self.negative_run(&canon_given),
            Some("hide") | Some("show") => {
                let i = self.row(&w, 1)?;
                self.show_row(i, w[0] == "show");
                Ok(format!("{} is {}", self.nodes[i].name, if self.nodes[i].shown { "shown" } else { "hidden" }))
            }
            // the eye of the folder "Sketches" of a part or an assembly
            Some("eye") => {
                let i = self.row(&w, 2)?;
                let count = self.sketches_in(i).len();
                if count == 0 {
                    return Err(format!("no sketch lies in {}: it has no folder Sketches (move row \"Sketch.1\" to \"{}\" puts one there)", self.nodes[i].name, self.nodes[i].name));
                }
                self.nodes[i].folder = w[1] == "on";
                Ok(format!("the sketches of {} are {} ({count})", self.nodes[i].name, if self.nodes[i].folder { "shown" } else { "hidden" }))
            }
            Some("move") => {
                let i = self.row(&w, 1)?;
                let to = if w.get(2) == Some(&"root") { None } else { Some(self.row(&w, 2)?) };
                let sketch = self.is_sketch(i);
                if let Some(t) = to {
                    let part = matches!(self.nodes[t].kind, Kind::Part(_)) && !self.is_sketch(t);
                    match (sketch, matches!(self.nodes[t].kind, Kind::Assembly)) {
                        (_, true) => {}
                        (true, _) if part => {}
                        (true, _) => return Err(format!("a sketch goes into a part, an assembly or the project, not into {}{}", self.nodes[t].name, if matches!(self.nodes[t].kind, Kind::Instance(_) | Kind::Sharer(_)) { " (an instance: move it into its part)" } else { "" })),
                        _ => return Err(String::from("only an assembly (or the project) can hold parts and assemblies; a part holds sketches only")),
                    }
                    // an assembly cannot go into itself or into what lies in it
                    let mut up = Some(t);
                    while let Some(u) = up {
                        if u == i {
                            return Err(String::from("an assembly cannot be moved into itself"));
                        }
                        up = self.nodes[u].parent;
                    }
                }
                // the row, and with it all that lies in it, stays where it is in space: only its
                // own place changes, to that of what holds it now. From now on it moves with that.
                // (nothing is computed when old and new stand alike: no digit is lost)
                let (world, was) = (self.pose_of(i), self.above(i));
                self.nodes[i].parent = to;
                let above = self.above(i);
                if above != was {
                    (self.nodes[i].turn, self.nodes[i].shift) = seen_from(&above, &world);
                }
                Ok(format!("{} moved to {}", self.nodes[i].name, to.map_or("the project", |t| self.nodes[t].name.as_str())))
            }
            // a line of the history of the active part, as a saved part file has it: it makes the
            // part without a sketch object
            Some("history") => {
                if !self.has_part() {
                    return Err(String::from("history: there is no part"));
                }
                let line = cmd_given.trim().strip_prefix("history").unwrap_or("").trim();
                if let Some(done) = self.history_words(line).or_else(|| self.history_step(line)) {
                    return done;
                }
                self.part_doc_mut().run(line)
            }
            // drawing goes into the open sketch; with none open it starts one on XY at the root
            Some(word) if matches!(word, "rect" | "line" | "touchline" | "poly" | "polyarc" | "chainarc" | "ngon" | "circle" | "chain" | "aux" | "curves" | "spline" | "ellipse" | "parabola" | "conic") || (word == "mark" && (self.sketch_open() || !self.has_part() || self.empty_part().is_some())) => {
                if self.sketch_open() {
                    let said = self.draw_once(cmd_given)?;
                    return Ok(self.show_drawn(said));
                }
                let new = self.apply("sketch xy")?;
                let said = self.draw_once(cmd_given);
                if said.is_err() {
                    self.nodes.pop();
                    self.open = NONE;
                }
                said.map(|m| format!("{m} ({new})"))
            }
            // these change what is drawn: only a sketch has it
            Some(word @ ("len" | "dia" | "moveline" | "movecircle" | "movepiece" | "mirrorpiece" | "roundcorner" | "clear" | "auxline" | "auxcircle" | "auxhelper" | "auxset")) => match self.sketch_open() {
                true => self.doc_mut().run(cmd_given).map(|said| self.show_drawn(said)),
                false => Err(format!("{}: no sketch is open: open one (activate row \"Sketch.1\") or draw one", if word.starts_with("aux") { "aux" } else { word })),
            },
            Some("delpiece" | "delsize") => match self.sketch_open() {
                true => self.doc_mut().run(cmd_given).map(|said| self.show_drawn(said)),
                false => Err(String::from("delete: no sketch is open: open one (activate row \"Sketch.1\")")),
            },
            // a box folded from one sheet draws its own profile: a part without a sketch
            Some("tray") => {
                let to = self.empty_part();
                let name = match to {
                    Some(t) => self.nodes[t].name.clone(),
                    None => self.numbered("Part", &[]),
                };
                let mut doc = Doc::new(&name, WORLD, "XY");
                (doc.default_height, doc.quality) = (self.height, self.quality);
                let said = doc.run(cmd_given)?;
                let above = self.home.map_or((ID, [0.0; 3]), |h| self.pose_of(h));
                let name = self.seat(to, doc, above);
                Ok(format!("{name}: {said}"))
            }
            // a chamfer on edges changes the active part, whatever sketch is open
            Some("deface") => match self.has_part() {
                true => self.change_part(cmd_given),
                false => Err(String::from("there is no active part: activate the part whose faces are to go (activate row \"Part.1\")")),
            },
            Some("shiftface") => self.shift_faces(cmd_given),
            Some("chamfer") => match self.has_part() {
                true => self.change_part(cmd_given),
                false => Err(String::from("there is no part: chamfer needs a part (draw a sketch and pull it)")),
            },
            Some("extrude" | "revolve" | "helix" | "sheet" | "conecut") if self.sketch_open() => self.pull_used(&w, cmd_given),
            Some(word @ ("extrude" | "revolve" | "helix" | "sheet" | "conecut")) if !self.has_part() || self.empty_part().is_some() => Err(format!("{word}: no sketch is open: draw one, or open one (activate row \"Sketch.1\")")),
            // everything else changes the active part (a pull with no sketch open: the numbers of
            // the step of its history that was made last, or that `edit sketch <n>` chose)
            Some(word) if !self.has_part() => Err(crate::answers::plain(word, format!("there is no part: {word} needs a part (draw a sketch and pull it)"))),
            word => self.change_part(cmd_given).map_err(|e| crate::answers::plain(word.unwrap_or(""), e)),
        }
    }

    // turns the open sketch into geometry. WHICH PART it goes into:
    // 1. a sketch on a face of a part (sketch add|cut ...) changes THAT part;
    // 2. else, when the active part is still empty (made with `part`), the body goes into it;
    // 3. else a NEW part is made, in the active assembly or at the root: for a straight extrude
    //    one part for every separate outline, for all others one part.
    // The part that was made or changed is the active one after that (of several the last); the
    // sketch stays open, shown and as it is. The part keeps a frozen copy of the outline.
    pub(crate) fn pull(&mut self, w: &[&str], cmd: &str) -> Result<String, String> {
        let s = self.open;
        // a free sketch that is turned into the active part: `revolve cut`, `revolve add`
        let onto = match (self.tied(s), w) {
            (None, ["revolve", op @ ("add" | "cut"), ..]) => Some(self.turn_target().ok_or(format!("revolve {op}: no part with a body is active: activate the part it changes first (activate row <part>; double click it in the tree)"))?),
            (t, _) => t,
        };
        if let Some(t) = onto {
            let mut d = self.with_step(s, t)?;
            let said = d.run(cmd)?;
            self.did_it(self.nodes[t].kind.part(), &d)?;
            self.nodes[t].kind = Kind::Part(d);
            self.part = t;
            return Ok(format!("{}: {said}; the sketch stays as it is and is free of it", self.nodes[t].name));
        }
        let (stand, n) = crate::doc::Stand::read(w.get(2..).unwrap_or(&[])).unwrap_or_default();
        if w[0] == "extrude" && w[1].replace(',', ".").parse::<f64>().is_ok() && (w.len() == 2 + n || (w.len() == 4 + n && w[2 + n] == "angle")) {
            return self.apply(&format!("make height {}{}{}", w[1], stand.words(), if w.len() == 4 + n { format!(" angle {}", w[3 + n]) } else { String::new() }));
        }
        let to = self.empty_part();
        let world = self.pose_of(s);
        let (name, pose) = match to {
            Some(t) => (self.nodes[t].name.clone(), self.pose_of(t)),
            None => (self.numbered("Part", &[]), world),
        };
        let mut doc = self.doc().snapshot(&name, frame_for(&pose, &world, self.doc().frame()));
        let said = doc.run(cmd)?;
        let name = self.seat(to, doc, world);
        // (the body the panel showed in the sketch itself goes: it lay on the new part, in the same place)
        if let Kind::Part(d) = &mut self.nodes[s].kind {
            d.cancel_preview();
        }
        Ok(format!("{}{name}: {said}; the sketch stays as it is and is free of it", if to.is_some() { "" } else { "new part " }))
    }

    /// where a new vase stands: on the plane of the open sketch, whose one closed outline is its section (`sketch`), else on
    /// XY of the place new parts go to
    pub(crate) fn vase_stand(&self, sketch: bool) -> Result<(Option<cadaster_kernel::Outline>, Pose), String> {
        if !sketch {
            return Ok((None, self.home.map_or((ID, [0.0; 3]), |h| self.pose_of(h))));
        }
        if !self.sketch_open() {
            return Err(String::from("vase: section sketch needs an open sketch with one closed outline around its zero point: draw one, or open one (activate row <sketch>)"));
        }
        let d = self.sketch_doc();
        let outline = match &d.islands()[..] {
            [(o, holes)] if holes.is_empty() => crate::model::convert(o),
            [] => return Err(format!("vase: {} has no closed outline{}", d.name, d.no_outline().map_or(String::new(), |w| format!(": {w}")))),
            _ => return Err(format!("vase: {} has more than one closed outline: a vase takes one (the hollow comes from wall and floor)", d.name)),
        };
        let (f, (t, s)) = (d.frame(), self.pose_of(self.open));
        let o = apply(&t, f.o);
        let turn = mul(&t, &[[f.u[0], f.v[0], f.n[0]], [f.u[1], f.v[1], f.n[1]], [f.u[2], f.v[2], f.n[2]]]);
        Ok((Some(outline), (turn, [0, 1, 2].map(|i| o[i] + s[i]))))
    }

    // puts a finished body into the tree: into the empty part `to`, which keeps its name, colour
    // and material, or as a new part that stands at `world`. It is the active part then
    fn seat(&mut self, to: Option<usize>, mut doc: Doc, world: Pose) -> String {
        let name = doc.name.clone();
        match to {
            Some(t) => {
                if let Kind::Part(old) = &self.nodes[t].kind {
                    doc.take_words(old);
                }
                self.nodes[t].kind = Kind::Part(Box::new(doc));
                self.part = t;
            }
            None => {
                let above = self.home.map_or((ID, [0.0; 3]), |h| self.pose_of(h));
                let (turn, shift) = seen_from(&above, &world);
                self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Part(Box::new(doc)), shown: true, shift, turn, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
                self.part = self.nodes.len() - 1;
            }
        }
        name
    }

    /// the row lies in this one, however deep
    fn lies_in(&self, i: usize, top: usize) -> bool {
        self.nodes[i].parent.is_some_and(|p| p == top || self.lies_in(p, top))
    }

    /// a line `copy ...` with the way the parts of an assembly are copied written out, and what was
    /// filled in; every other line as it is. Refused: a row after `own` that is not in it
    fn copy_form(&self, canon: &str) -> Result<(String, Option<&'static str>), String> {
        let Some(ask) = crate::pairs::copy_ask(canon) else { return Ok((canon.to_string(), None)) };
        // (a row that is not there: the command itself says so)
        let Ok(rows) = ask.rows.iter().map(|r| self.find(r)).collect::<Result<Vec<_>, _>>() else { return Ok((canon.to_string(), None)) };
        // a copy of a protected standard part is an ordinary part: the line says so, so that the
        // copies of an older file stay what they were
        let locked = |i: usize| matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Sharer(_)) && self.doc_at(i).is_some_and(crate::addons::library::protected);
        let word = |line: String, free: bool| if free && !self.replaying && !ask.released { format!("{line} {}", crate::pairs::OWN_PART) } else { line };
        let tops: Vec<usize> = rows.iter().copied().filter(|&i| matches!(self.nodes[i].kind, Kind::Assembly)).collect();
        let names = |v: &[usize]| v.iter().map(|&i| self.name_of(i)).collect::<Vec<_>>().join(" ");
        if tops.is_empty() {
            return match ask.parts.is_some() || !ask.own.is_empty() {
                true => Err(format!("copy: {} is not an assembly: {} says how the parts of an assembly are copied (a copy of a part is always a part of its own; the same part once more: instance row {})", names(&rows), if ask.parts.is_some() { "parts" } else { "own" }, names(&rows))),
                false => Ok((word(canon.to_string(), rows.iter().any(|&i| locked(i))), None)),
            };
        }
        let own = ask.own.iter().map(|r| self.find(r).map_err(|e| format!("copy: own: {e}"))).collect::<Result<Vec<_>, _>>()?;
        for &r in &own {
            if !tops.iter().any(|&t| self.lies_in(r, t)) {
                return Err(format!("copy: own {}: that row does not lie in {}. Nothing was copied", self.name_of(r), names(&tops)));
            }
            if self.is_sketch(r) {
                return Err(format!("copy: own {}: that is a sketch, own takes parts and assemblies. The sketches come along with the word sketches", self.name_of(r)));
            }
        }
        let mut line = format!("copy row {} parts {}", names(&rows), ask.parts.as_deref().unwrap_or("instances"));
        if !own.is_empty() {
            line += &format!(" own {}", names(&own));
        }
        if ask.sketches {
            line += " sketches";
        }
        if ask.released {
            line += &format!(" {}", crate::pairs::OWN_PART);
        }
        // own copies are made of these rows, and of the parts the instances after `own` show
        let deep = ask.parts.as_deref() == Some("copies");
        let copied = |i: usize| (deep && tops.iter().any(|&t| self.lies_in(i, t))) || own.iter().any(|&o| o == i || self.lies_in(i, o));
        let free = (0..self.nodes.len()).any(|i| locked(self.owner(i)) && copied(i)) || rows.iter().any(|&i| locked(i));
        let line = word(line, free);
        Ok((line, ask.parts.is_none().then_some("parts instances")))
    }

    // a copy of a part, a sketch, or an assembly with all that lies in it. It stands exactly where
    // the first stands, and is the last row of the project after that.
    // A PART is an own copy; its sketches come along only when the line says `sketches`.
    // An ASSEMBLY keeps its tree. Its parts become instances of the parts they were copied from, or
    // own copies (all with `parts copies`, else the rows after `own`; an assembly there means
    // everything in it). An instance stays an instance: of the copy of its part where both were
    // copied by such a wide word, else of the part it had. An instance named after `own` itself
    // becomes a part of its own. Sketches come along with `sketches`; those in a part only when
    // that part is an own copy (an instance holds none).
    fn copy(&mut self, top: usize, ask: &crate::pairs::CopyAsk) -> Result<String, String> {
        enum As {
            Assembly,
            /// an own copy of the part or sketch of this row
            Own(usize),
            Instance(usize),
            /// an instance of the copy of this row
            OfCopy(usize),
        }
        let own = ask.own.iter().map(|r| self.find(r)).collect::<Result<Vec<_>, _>>()?;
        // copied whole: by `parts copies`, or because it lies in an assembly after `own`
        // (a copied array has a source of its own; a protected standard part stays what it is: an instance)
        let whole = matches!(self.nodes[top].kind, Kind::Array(_)) && ask.parts.is_none();
        let bought = |c: usize| matches!(self.nodes[c].kind, Kind::Part(_) | Kind::Sharer(_)) && self.doc_at(c).is_some_and(crate::addons::library::protected);
        let deep = |c: usize| ask.parts.as_deref() == Some("copies") || own.iter().any(|&o| self.lies_in(c, o)) || (whole && !bought(c));
        let copied = |c: usize| c == top || (self.lies_in(c, top) && (deep(c) || own.contains(&c)));
        let (mut rows, mut last, mut left) = (vec![], vec![], 0);
        for c in std::iter::once(top).chain((0..self.nodes.len()).filter(|&c| self.lies_in(c, top))) {
            // (the members of an array are made anew for its copy)
            if c != top && self.member_of(c).is_some() {
                continue;
            }
            let way = match self.nodes[c].kind {
                Kind::Assembly | Kind::Array(_) | Kind::Mesh(_) => As::Assembly,
                Kind::Part(_) if self.is_sketch(c) && c != top => {
                    let with = self.nodes[c].parent.is_some_and(|p| matches!(self.nodes[p].kind, Kind::Assembly) || copied(p));
                    if !(ask.sketches && with) {
                        left += 1;
                        continue;
                    }
                    As::Own(c)
                }
                Kind::Part(_) | Kind::Sharer(_) if copied(c) => As::Own(c),
                Kind::Part(_) | Kind::Sharer(_) => As::Instance(c),
                Kind::Instance(s) if own.contains(&c) => As::Own(s),
                Kind::Instance(s) if deep(c) && copied(s) => As::OfCopy(s),
                Kind::Instance(s) => As::Instance(s),
            };
            // (the name of an instance needs the name of its part)
            if matches!(way, As::OfCopy(_)) { last.push((c, way)) } else { rows.push((c, way)) }
        }
        rows.append(&mut last);
        // the new rows; what they say of other rows is set right below
        let first = self.nodes.len();
        let mut new = std::collections::HashMap::new();
        let mut count = [0; 4];
        // copies of standard parts that are ordinary parts now
        let mut free = 0;
        // parts of the person that share a body share the copy of it too: the row of the body, and that of its copy
        let mut bodies: std::collections::HashMap<usize, usize> = std::collections::HashMap::new();
        for (c, way) in rows {
            let of = match way {
                As::Own(s) | As::Instance(s) => s,
                As::OfCopy(s) => new[&s],
                As::Assembly => c,
            };
            let (plain, under) = self.split(of);
            let name = self.numbered(&plain, if matches!(way, As::Instance(_) | As::OfCopy(_)) { &under } else { &[] });
            let holder = self.owner(of);
            let words = self.words_of(of);
            let kind = match (&way, self.doc_at(of)) {
                // (a line of before 0.0.54: the copy of a bolt is the same bolt)
                (As::Own(_), Some(d)) if d.model.is_some() && !ask.released => {
                    count[0] += 1;
                    self.tints += 1;
                    Kind::Sharer(holder)
                }
                (As::Own(_), Some(_)) if bodies.contains_key(&holder) => {
                    count[0] += 1;
                    Kind::Sharer(bodies[&holder])
                }
                (As::Own(_), Some(d)) => {
                    let mut d = Box::new(d.clone());
                    if d.model.is_none() && !d.free {
                        bodies.insert(holder, self.nodes.len());
                    }
                    // a copy is a new part
                    (d.name, d.tint, d.body) = (name.clone(), None, None);
                    if ask.released && crate::addons::library::protected(&d) {
                        d.release();
                        free += 1;
                    }
                    count[if d.free { 3 } else { 0 }] += 1;
                    Kind::Part(d)
                }
                (As::Assembly, _) => match &self.nodes[of].kind {
                    Kind::Array(a) => Kind::Array(a.clone()),
                    Kind::Mesh(u) => Kind::Mesh(u.clone()),
                    _ => {
                        count[2] += 1;
                        Kind::Assembly
                    }
                },
                _ => {
                    count[1] += 1;
                    Kind::Instance(of)
                }
            };
            let n = &self.nodes[c];
            // the rows in it keep their eyes; the copy itself is shown
            let (shown, folder) = (n.shown || c == top, (c == top && self.is_sketch(c)) || n.folder || matches!(kind, Kind::Instance(_) | Kind::Sharer(_)) || !ask.sketches);
            let own = matches!(kind, Kind::Part(_) | Kind::Sharer(_)) && !matches!(&kind, Kind::Part(d) if d.free);
            let node = Node { name, parent: n.parent, kind, shown, shift: n.shift, turn: n.turn, fixed: n.fixed.clone(), joined: n.joined.clone(), folder, item: 0, hinge: self.hinge_of(c) };
            new.insert(c, self.nodes.len());
            self.nodes.push(node);
            if own {
                self.give_words(self.nodes.len() - 1, words);
            }
        }
        // the name of a row that was copied with it, as the copies call it
        let names: std::collections::HashMap<String, (String, bool)> = new.iter().map(|(&c, &k)| (self.nodes[c].name.clone(), (self.nodes[k].name.clone(), matches!(self.nodes[k].kind, Kind::Part(_))))).collect();
        let sketch = self.is_sketch(top);
        for (&c, &k) in &new {
            let n = &mut self.nodes[k];
            if c != top {
                n.parent = n.parent.map(|p| new[&p]);
            }
            // marks: a tie to a row that came along goes to its copy; a tie to a row outside (and
            // every tie of the copy itself) is left, so that the copy can be moved
            n.fixed = n.fixed.take().filter(|_| c != top).and_then(|(row, mark, flip)| Some((names.get(&row)?.0.clone(), mark, flip)));
            n.joined = match c != top && n.joined.first().is_some_and(|j| names.contains_key(&j.1)) {
                true => n.joined.drain(..).filter_map(|(own, row, mark)| Some((own, names.get(&row)?.0.clone(), mark))).collect(),
                false => vec![],
            };
            if let Kind::Part(d) = &mut n.kind {
                for (_, tool) in &mut d.combined {
                    if let Some((name, _)) = names.get(tool) {
                        *tool = name.clone();
                    }
                }
                if let Some((b, (name, _))) = d.bore.as_mut().and_then(|b| { let n = names.get(&b.of)?; Some((b, n)) }) {
                    b.of = name.clone();
                }
                // a sketch on a face pulls into the copy of that part; its copy is an instance: into
                // no part. A sketch copied by itself stays with the part
                if let Some((name, part)) = d.face.as_ref().filter(|_| !sketch).and_then(|f| names.get(&f.part)) {
                    match (*part, &mut d.face) {
                        (true, Some(f)) => f.part = name.clone(),
                        _ => d.face = None,
                    }
                }
            }
        }
        for k in first..self.nodes.len() {
            self.array_copied(k, &names);
        }
        // the copy itself goes to the end: it is the newest row
        let (name, base) = (self.nodes[first].name.clone(), self.nodes[top].name.clone());
        self.nodes[first..].rotate_left(1);
        let end = self.nodes.len() - 1;
        let moved = |k: usize| if k < first { k } else if k == first { end } else { k - 1 };
        for n in &mut self.nodes[first..] {
            n.parent = n.parent.map(moved);
            if let Kind::Instance(s) | Kind::Sharer(s) = &mut n.kind {
                *s = moved(*s);
            }
        }
        let many = |n: usize, one: &str, more: &str| format!("{n} {}", if n == 1 { one } else { more });
        let sketches = |n: usize| many(n, "sketch", "sketches");
        let note = match (left, ask.sketches) {
            (0, _) => String::new(),
            (n, false) => format!("; {} in it not copied (the word sketches copies them)", sketches(n)),
            (n, true) => format!("; {} not copied: they lie in parts that are instances here", sketches(n)),
        };
        Ok(match self.nodes[end].kind {
            Kind::Array(ref a) => format!("{name} is a copy of the array {base} with a first one of its own (\"{}\"), it lies on it until it is moved{note}", a.source),
            Kind::Assembly => {
                let what: Vec<String> = [(count[1], "instance", "instances"), (count[0], "own part", "own parts"), (count[2] - 1, "assembly", "assemblies"), (count[3], "sketch", "sketches")].iter().filter(|x| x.0 > 0).map(|&(n, one, more)| many(n, one, more)).collect();
                format!("{name} is a copy of the assembly {base}, it lies on it until it is moved; in it: {}{note}", if what.is_empty() { String::from("nothing") } else { what.join(", ") }) + &match free {
                    0 => String::new(),
                    1 => String::from("; 1 copy of a standard part is an ordinary part now"),
                    n => format!("; {n} copies of standard parts are ordinary parts now"),
                }
            }
            Kind::Mesh(_) => format!("{name} is the mesh {base} once more, it lies on it until it is moved"),
            _ if free > 0 => format!("{name} is a part of your own now, not a standard part; it lies on {base} until it is moved{note}"),
            _ => {
                let with = if count[3] > 0 && !sketch { format!(", with {}", sketches(count[3])) } else { String::new() };
                format!("{name} is a {} of its own{with}, it lies on {base} until it is moved{note}", if sketch { "sketch" } else { "part" })
            }
        })
    }

    // the name of a flat pattern: that of Leg.2 is "Leg flat.2" when it is free, else the next
    // free number (the second number belongs to instances)
    fn flat_name(&mut self, of: usize) -> String {
        let (plain, nums) = self.split(of);
        let name = format!("{plain} flat");
        if let Some(n) = nums.first() {
            let label = format!("{name}.{n}");
            // (a label that was given out once is not used again)
            if !self.taken(&label) && !self.names.contains_key(&label) {
                let count = self.counts.entry(format!("{name}\u{1}")).or_insert(0);
                *count = (*count).max(*n);
                self.names.insert(label.clone(), (name, vec![*n]));
                return label;
            }
        }
        self.numbered(&name, &[])
    }
}

// ---------------------------------------------------------------- the inner form (inner.rs): what a .cdg file keeps

impl Project {
    /// the model as it stands, with its bodies: everything but the log (it is the formula, the file holds it as text) and
    /// what is worked out from the rest (`placed`) or belongs to the program (settings, the selection)
    pub(crate) fn put_state(&self, w: &mut crate::inner::Out) {
        use crate::inner::Inner;
        // every field is named here, so that the compiler asks where a new one belongs: it is kept (behind the count of the added ones,
        // and read in `take_state`), or it stands in the second list, with the reason why it is not
        let Self {
            log, up, tints, nodes, part, open, home, missing, waiting, names, counts, items, ways,
            // worked out from the rest when the state is taken (settle, note_stood)
            placed: _, stood: _, tie_trouble: _,
            // the settings of the program: it sets them before a project is read, or before every line
            densities: _, split_one: _, height: _, quality: _, fillet_tolerance: _, detail: _, number_names: _, commas: _, comma_used: _, hide_tools: _, loft_ruled: _, loft_by_length: _, sweep_zero: _, sweep_upright: _, mesh_fit: _, recognising: _, offset_sharp: _, shell_out: _, point_level: _, text_stroke: _, text_gap: _, take_apart: _, inner_holes: _, over_edge: _, follow: _,
            // only while a line runs, a file is read, a panel is open or the mouse drags
            trial: _, shown_only: _, hiding: _, cuts_wait: _, following: _, carried: _, left: _, numbering: _, pinned: _, replaying: _, held: _,
            // of the window and the disk
            selection: _, imports: _, blank: _,
            // the numbers it was built with: a section of its own in the file (built_with.rs `put_with`)
            with: _, logged: _, began: _, of_file: _, unknown: _, with_read: _,
            // a section of its own too (hands.rs `put_hands`)
            hands: _,
            #[cfg(test)]
            refuse_at: _,
        } = self;
        w.mark(const { crate::inner::mark_of("Project 2") });
        (log.len(), *up, *tints).put(w);
        nodes.put(w);
        (*part, *open, *home).put(w);
        (missing.clone(), *waiting).put(w);
        names.put(w);
        counts.put(w);
        items.put(w);
        w.added(1);
        // how the tools stood when they were used last: with the last digits of another way a part would be made again after opening
        let mut ways: Vec<((String, String), Pose)> = ways.iter().map(|(k, p)| (k.clone(), *p)).collect();
        ways.sort_by(|a, b| a.0.cmp(&b.0));
        ways.put(w);
    }

    /// takes the place of an EMPTY project: the rows and bodies of `r`, and the log they belong to. An error: nothing changed
    pub(crate) fn take_state(&mut self, r: &mut crate::inner::In, log: Vec<String>) -> Result<(), String> {
        use crate::inner::Inner;
        r.mark(const { crate::inner::mark_of("Project 2") }, "Project")?;
        let (count, up, tints) = <(usize, char, usize)>::take(r)?;
        let mut nodes = Vec::<Node>::take(r)?;
        let (part, open, home) = <(usize, usize, Option<usize>)>::take(r)?;
        let (missing, waiting) = <(Vec<String>, usize)>::take(r)?;
        let (names, counts) = (Inner::take(r)?, Inner::take(r)?);
        let items = Vec::<Item>::take(r)?;
        let ways = if r.added(1, "Project")? > 0 { Vec::<((String, String), Pose)>::take(r)? } else { vec![] };
        if r.left() > 0 {
            return Err(String::from("there is more in it than this program knows"));
        }
        if count != log.len() {
            return Err(format!("it was made of {count} commands, the formula has {}", log.len()));
        }
        // the blank under the teeth of a gear is not in the file: its numbers give it again
        for n in &mut nodes {
            if let Kind::Part(d) = &mut n.kind {
                d.give_blank()?;
            }
        }
        let nodes = nodes;
        let n = nodes.len();
        let here = |i: usize| i < n || i == NONE;
        // a row stands under rows only, and never under itself
        let hangs = |mut i: usize| {
            for _ in 0..=n {
                match nodes[i].parent {
                    None => return true,
                    Some(p) if p < n => i = p,
                    _ => return false,
                }
            }
            false
        };
        let sound = |k: &Kind| match k {
            Kind::Part(d) => d.sound(),
            Kind::Instance(s) => matches!(nodes.get(*s).map(|x| &x.kind), Some(Kind::Part(_) | Kind::Sharer(_))),
            Kind::Sharer(s) => matches!(nodes.get(*s).map(|x| &x.kind), Some(Kind::Part(_))),
            _ => true,
        };
        if !here(part) || !here(open) || !home.is_none_or(|h| h < n) || !(0..n).all(|i| hangs(i) && sound(&nodes[i].kind)) {
            return Err(String::from("its rows do not fit together"));
        }
        (self.up, self.tints, self.nodes, self.part, self.open, self.home) = (up, tints, nodes, part, open, home);
        (self.missing, self.waiting, self.names, self.counts, self.log) = (missing, waiting, names, counts, log);
        self.items = items;
        if let Some(t) = self.with_read.take() {
            self.take_with(&t);
        }
        self.ways = ways.into_iter().collect();
        self.sync_items();
        self.forget_lost_holes();
        self.holes_known();
        // where the parts with negative bodies stand now is what the next move is compared with (repeats.rs, carry)
        self.note_stood();
        self.settle();
        Ok(())
    }

    /// the lines of a project file that make the log: every command, and the marked lines that were refused
    pub(crate) fn log_of(text: &str) -> Vec<String> {
        entries(text).into_iter().filter(|l| !l.starts_with('#') || held::is_mark(l)).collect()
    }
}
