// moving faces: the sibling of deleting.rs. The command `move face <id> ... by <dx> <dy> <dz> row "Part"` (a step of the part, doc_delete.rs) and
// what it does to a body. The faces go by the vector, the faces round them grow or shrink until they meet again; the geometry is the
// kernel's (`move_faces`). What the mouse does with it (the frame, the drag, the handle) is in moving.rs.
//
// The vector and the points are in the coordinates of the PART the row stands for (an instance that lies turned has its own).
use crate::deleting::{self, FacePick, Gone};
use crate::fillet;
use crate::model::Frame;
use crate::pairs::{Ctx, Norm};
use cadaster_kernel::{self as kernel, Body, FaceId};

type V3 = [f64; 3];

/// the last word of a line that belongs to the one before it: both came of one drag, `undo` takes both back
pub(crate) const WITH_BEFORE: &str = "with_before";

/// a step that moves faces, as the body needs it (`by` in the coordinates of the part)
#[derive(Clone, Debug)]
pub struct Shifting {
    pub picks: Vec<FacePick>,
    pub by: V3,
}

/// moves the faces of a step
pub fn lay(body: &mut Body, frame: &Frame, s: &Shifting, step: usize) -> Result<fillet::Round, String> {
    let mut ids: Vec<u32> = vec![];
    for p in &s.picks {
        let f = deleting::find(body, frame, p)?;
        if !ids.contains(&f) {
            ids.push(f);
        }
    }
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let by = [dot(s.by, frame.u), dot(s.by, frame.v), dot(s.by, frame.n)];
    let faces: Vec<FaceId> = ids.iter().map(|f| FaceId(*f)).collect();
    let made = crate::times::of("move faces", || kernel::move_faces(body, &faces, by)).map_err(|e| format!("refused: {}. The part stays as it was", deleting::placed(&e.text, frame)))?;
    // (what the faces were before: that is what the step has to find again)
    let picks = ids.iter().map(|&f| FacePick::Id(f, deleting::mark(body, frame, f))).collect();
    let n = ids.len();
    let said = format!("moved {n} {} by {}: {}", if n == 1 { "face" } else { "faces" }, way(s.by), made.what);
    *body = made.body;
    let gone = Gone { picks, faces: n, what: made.what, said };
    Ok(fillet::Round { step, picks: vec![], edges: vec![], named: 0, faces: vec![], said: vec![], care: vec![], other: vec![], turned: vec![], gone: Some(gone) })
}

/// "5 0 0"
pub(crate) fn way(by: V3) -> String {
    by.map(|x| crate::doc::short(x + 0.0)).join(" ")
}

// ---------------------------------------------------------------- the command

const EXAMPLE: &str = "move face 6 7 by 0 0 5   or   move face near 20 15 5 by 2 0 0 row \"Plate.1\"   (faces by number, the face nearest to a point, or edge 9: the fillet or chamfer that an edge borders; by: the way in mm in the coordinates of the part; no row: the one that is selected, else the active part; the faces round them grow or shrink until they meet again)";

fn wrong(why: &str) -> String {
    format!("move face: {why}. It is: {EXAMPLE}")
}

/// what such a line says
pub(crate) struct Asked {
    pub picks: Vec<FacePick>,
    pub by: V3,
    /// the quoted name
    pub row: Option<String>,
    pub joined: bool,
}

/// `args`: the words after `move`
pub(crate) fn ask(args: &[String]) -> Result<Asked, String> {
    let at = args.iter().position(|a| a == "by").ok_or_else(|| wrong("by and the way are missing"))?;
    let picks = deleting::ask(&args[..at]).map_err(|e| wrong(e.trim_start_matches("delete face: ").split(". It is: ").next().unwrap_or("which faces")))?;
    let v: Vec<f64> = args[at + 1..].iter().take(3).filter_map(|v| v.parse().ok()).filter(|v: &f64| v.is_finite()).collect();
    let [x, y, z] = v[..] else { return Err(wrong("by needs three numbers: dx dy dz")) };
    let (mut row, mut joined) = (None, false);
    let mut rest = args[at + 4..].iter();
    while let Some(w) = rest.next() {
        match w.as_str() {
            "row" if row.is_none() => row = Some(rest.next().filter(|r| !r.is_empty()).ok_or_else(|| wrong("row needs a name"))?.clone()),
            WITH_BEFORE => joined = true,
            w => return Err(wrong(&format!("{w} is not understood here"))),
        }
    }
    Ok(Asked { picks, by: [x, y, z], row, joined })
}

/// is this `move` the one for faces
pub(crate) fn is_ours(args: &[String]) -> bool {
    deleting::is_ours(args)
}

/// the part of the line that the part itself keeps
pub(crate) fn inner(a: &Asked) -> String {
    let mut words = String::new();
    let mut last = "";
    for p in &a.picks {
        let (word, text) = match p {
            FacePick::Id(n, _) => ("face", format!("{n}")),
            FacePick::Near([x, y, z]) => ("near", format!("{x} {y} {z}")),
            FacePick::Edge(n) => ("edge", format!("{n}")),
        };
        if words.is_empty() && word != "face" {
            words += " face";
        }
        if word != last || word == "near" {
            words += &format!(" {word}");
        }
        last = word;
        words += &format!(" {text}");
    }
    let [x, y, z] = a.by.map(|v| v + 0.0);
    format!("move{words} by {x} {y} {z}")
}

/// the line as the log keeps it; the words inside read `shiftface` first (`move` is the word for rows)
pub(crate) fn line(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let mut a = ask(args)?;
    let mut canon = inner(&a);
    let mut defaults = vec![];
    if !c.inside {
        if a.row.is_none() {
            let (row, said) = match (&c.selected[..], &c.part) {
                ([one], _) => (one.clone(), format!("the selected row {one}")),
                ([], Some(p)) => (p.clone(), format!("the active part {p}")),
                ([], None) => return Err(wrong("there is no active part: name the row")),
                (many, _) => return Err(wrong(&format!("{} rows are selected and this works on one: name one", many.len()))),
            };
            defaults.push(said);
            a.row = Some(row);
        }
        if let Some(r) = &a.row {
            let r = r.trim_matches('"');
            canon += &format!(" row \"{r}\"");
        }
        if a.joined {
            canon += &format!(" {WITH_BEFORE}");
        }
    }
    let pos = format!("shiftface{}", &canon["move".len()..]);
    Ok(Norm { canon, pos, defaults })
}

/// how many lines at the end of a log one `undo` takes back: the last one, and those it belongs to
pub(crate) fn joined_from(log: &[String], at: usize) -> usize {
    let mut from = at;
    while from > 0 && log[from].starts_with("move face") && log[from].ends_with(WITH_BEFORE) {
        from -= 1;
    }
    from
}

