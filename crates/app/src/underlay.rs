// A MESH UNDER THE MODEL: `stl.open file "boat.stl"` shows the triangles of an STL file as a row of their own (Kind::Mesh), to model over.
// It is a REFERENCE and no part: it has no body, so nothing cuts it, joins it, exports it or counts it; what works on rows works on it (its
// eye, its name, moving, turning, deleting).
//
//   Underlay                the row: the path that was given, the size factor, the triangles when the file was there
//   read                    the files that were read, by path, time and length: undo and opening a project read each once
//   Project::open_mesh      `stl.open`. Only the PATH goes into the project, never the file or its triangles: a saved project that is
//                           passed on does not take the reference along. A file that is not there: the row stands without triangles
//   Project::mesh_form      `mesh.section`: where the plane of the open sketch cuts the triangles, as lines, arcs, circles, curves of the
//                           sketch (mesh_outline.rs). They are found once and WRITTEN INTO THE LINE, with what they came from (row, fit,
//                           tolerance): the line is run again without the file, and a live link can take the old lines up later
//   Project::mesh_run       runs such a line
use super::*;
use crate::mesh_outline::{fitted, Drawn, Fit, Side};
use crate::model::{Part, WORLD};
use crate::pairs::{self, Form, Norm, NO, REST};
use cadaster_kernel::{read_stl, Net, NetTree};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

type V3 = [f64; 3];

/// what is kept of a file
pub(crate) struct Read {
    pub net: Net,
    pub open_sides: usize,
    tree: OnceLock<Arc<NetTree>>,
}

#[derive(Clone)]
pub struct Underlay {
    /// as it was given
    pub file: String,
    pub scale: f64,
    /// None: the file could not be read, and why
    pub(crate) read: Result<Arc<Read>, String>,
    /// the triangles for the picture, in their place
    placed: Option<(Pose, Arc<Part>)>,
}

const OPEN: Form = Form { cmd: "stl.open", example: "stl.open file \"C:\\meshes\\boat.stl\"   or   stl.open file boat.stl name Reference scale 25.4   (shown as a reference to model over, no part; scale: a file in inches)", names: &[("file", REST), ("name", REST), ("scale", 1), (pairs::EXACT, 0)], repeat: NO, text: &["file", "name"] };

/// the words of `stl.open` as they are run
pub(crate) fn open_line(args: &[String]) -> Result<Norm, String> {
    let p = pairs::parse(&OPEN, args)?;
    let word = |n: &str| p.get(n).map(|v| v.join(" ").trim_matches('"').to_string()).filter(|s| !s.is_empty());
    let file = word("file").ok_or_else(|| pairs::refuse(&OPEN, "file is missing: which STL file"))?;
    let name = word("name").unwrap_or_default();
    let scale = match p.one("scale") {
        None => 1.0,
        Some(s) => s.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0).ok_or_else(|| pairs::refuse(&OPEN, "scale is a number above 0"))?,
    };
    let mut canon = format!("stl.open file \"{file}\"");
    if !name.is_empty() {
        canon += &format!(" name \"{name}\"{}", if p.has(pairs::EXACT) { " exact_name" } else { "" });
    }
    if scale != 1.0 {
        canon += &format!(" scale {scale}");
    }
    Ok(Norm { canon, pos: format!("stl.open \"{file}\" \"{name}\" {scale}"), defaults: vec![] })
}

/// where a mesh is looked for: the folder of the project file, and that of the program
#[derive(Clone, Copy, Default)]
struct Places<'a> {
    beside: Option<&'a Path>,
    program: Option<&'a Path>,
}

/// the part of a path behind its last bar (the path may be one of another computer)
pub(super) fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// the file: the path as it is kept (one that is not whole is seen from the folder of the project file, then from here and from the
/// folder of the program), then its name beside the project file, in the folder import-stl beside the program, beside the program
fn found(path: &str, at: Places) -> Option<PathBuf> {
    let (given, name) = (PathBuf::from(path), file_name(path));
    let mut tried: Vec<PathBuf> = vec![];
    if given.is_relative() {
        tried.extend(at.beside.map(|d| d.join(&given)));
    }
    tried.push(given.clone());
    tried.extend(at.program.filter(|_| given.is_relative()).map(|d| d.join(&given)));
    tried.extend(at.beside.map(|d| d.join(name)));
    tried.extend(at.program.map(|d| crate::places::stl_files(d).join(name)));
    tried.extend(at.program.map(|d| d.join(name)));
    tried.into_iter().find(|p| p.is_file())
}

/// the path of a file as a project in `folder` keeps it (setting mesh.path): relative, when it lies in that folder or below; else whole
fn kept(whole: &str, folder: &Path, how: &str) -> String {
    match how {
        "full" => whole.to_string(),
        "name" => file_name(whole).to_string(),
        _ => {
            let real = |p: &Path| p.canonicalize().unwrap_or_else(|_| p.to_path_buf());
            let (file, folder) = (real(Path::new(whole)), real(folder));
            // (written with / on every system: it is read again on all of them)
            file.strip_prefix(&folder).map_or(whole.to_string(), |p| p.iter().map(|x| x.to_string_lossy()).collect::<Vec<_>>().join("/"))
        }
    }
}

fn read(path: &str, places: Places) -> Result<Arc<Read>, String> {
    type Key = (PathBuf, Option<std::time::SystemTime>, u64);
    static SEEN: Mutex<Vec<(Key, Arc<Read>)>> = Mutex::new(vec![]);
    let at = found(path, places).ok_or_else(|| format!("there is no file {path}"))?;
    let m = std::fs::metadata(&at).map_err(|e| format!("{path} cannot be read: {e}"))?;
    let key = (at.clone(), m.modified().ok(), m.len());
    if let Some(r) = SEEN.lock().ok().and_then(|s| s.iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return Ok(r);
    }
    let bytes = std::fs::read(&at).map_err(|e| format!("{path} cannot be read: {e}"))?;
    let net = read_stl(&bytes).map_err(|e| format!("{path} is not read: {e}"))?;
    let r = Arc::new(Read { open_sides: net.open_sides(), net, tree: OnceLock::new() });
    if let Ok(mut s) = SEEN.lock() {
        s.retain(|x| x.0 .0 != at);
        s.insert(0, (key, r.clone()));
        s.truncate(8);
    }
    Ok(r)
}

/// triangles for the picture: every one lit by itself, so that the net can be seen
fn picture(net: &Net, scale: f64, (turn, shift): &Pose) -> Part {
    let put = |p: &V3| { let r = apply(turn, p.map(|v| v * scale)); [0, 1, 2].map(|k| r[k] + shift[k]) };
    let points: Vec<V3> = net.points.iter().map(put).collect();
    let normals = net.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|k| points[k as usize]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let l = n.iter().map(|x| x * x).sum::<f64>().sqrt().max(num!(guard.division.mesh));
        [n.map(|x| (x / l) as f32); 3]
    }).collect();
    let (lo, hi) = points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(l, h), p| ([0, 1, 2].map(|k| l[k].min(p[k])), [0, 1, 2].map(|k| h[k].max(p[k]))));
    Part {
        triangles: net.triangles.clone(),
        normals,
        face_of: vec![0; net.triangles.len()],
        edges: vec![],
        seams: Default::default(),
        folds: Default::default(),
        sorted: Default::default(),
        screen: Default::default(),
        ridges: vec![],
        volume: 0.0,
        faces: 0,
        holes: 0,
        not_cut: None,
        tools_failed: false,
        idle: vec![],
        notes: Default::default(),
        undrilled: None,
        middle: [0, 1, 2].map(|k| (lo[k] + hi[k]) / 2.0),
        reach: (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt() / 2.0,
        step: String::new(),
        solid: cadaster_kernel::Body::empty(),
        base: WORLD,
        flat: None,
        read: None,
        rounds: vec![],
        points,
    }
}

/// a mesh that is only a picture and stands for no body: its corners lit smoothly where one face goes on
pub(crate) fn plain(m: &cadaster_kernel::Mesh) -> Part {
    let mut p = picture(&Net { points: m.points.clone(), triangles: m.triangles.clone(), ..Default::default() }, 1.0, &(crate::project::ID, [0.0; 3]));
    p.normals = crate::model::normals_sorted(m);
    p
}

// a full file (.cdg) keeps of a mesh what a formula keeps: the path and the factor (the file is looked for when the rows settle)
impl crate::inner::Inner for Underlay {
    fn put(&self, w: &mut crate::inner::Out) {
        self.file.put(w);
        self.scale.put(w);
    }
    fn take(r: &mut crate::inner::In) -> Result<Underlay, String> {
        Ok(Underlay { file: crate::inner::Inner::take(r)?, scale: crate::inner::Inner::take(r)?, read: Err(String::from(NOT_LOOKED)), placed: None })
    }
}

/// a mesh of a full file whose STL file was not looked for yet
const NOT_LOOKED: &str = "not looked for yet";

impl Underlay {
    /// what the list of the project says of it
    pub(crate) fn words(&self) -> String {
        match &self.read {
            Ok(r) => {
                let size = r.net.bounds().map_or([0.0; 3], |[a, b]| [0, 1, 2].map(|k| (b[k] - a[k]) * self.scale));
                let net = if r.open_sides == 0 { format!("closed, {} mm3", crate::doc::short(r.net.volume() * self.scale.powi(3))) } else { format!("not closed: {} open sides", r.open_sides) };
                let left = if r.net.empty > 0 { format!(", {} triangles without a size left out", r.net.empty) } else { String::new() };
                format!("mesh for reference, no part: {} triangles, {} x {} x {} mm, {net}{left}, file {}", r.net.triangles.len(), crate::doc::short(size[0]), crate::doc::short(size[1]), crate::doc::short(size[2]), self.file)
            }
            Err(why) => format!("mesh for reference, no part: not shown: {why}. Only its path is kept in a project: put the file there, or into the folder import-stl beside the program, and open the project again"),
        }
    }
}

/// the triangles of a file, looked for as `stl.open` does (recognising.rs)
pub(super) fn file_net(path: &str, p: &Project) -> Result<Net, String> {
    read(path, p.mesh_places()).map(|r| r.net.clone())
}

impl Underlay {
    /// the triangles as they are in the file, and the size factor
    pub(crate) fn net(&self) -> Result<(&Net, f64), String> {
        self.read.as_ref().map(|r| (&r.net, self.scale)).map_err(String::clone)
    }
}

/// the file of a line `stl.open file "..." ...`
fn file_of(line: &str) -> Option<&str> {
    line.strip_prefix("stl.open file \"")?.split('"').next()
}

fn with_file(line: &str, file: &str) -> String {
    match file_of(line) {
        Some(old) => format!("stl.open file \"{file}\"{}", &line["stl.open file \"".len() + old.len() + 1..]),
        None => line.to_string(),
    }
}

const SECTION: &str = "mesh.section row \"Boat.1\"   or   mesh.section row \"Boat.1\" fit lines|arcs|spline within 0.05   (where the plane of the open sketch cuts the mesh, drawn into the sketch; fit arcs: lines, arcs and circles; within: how far they may pass the points of the mesh, mm; least <mm>: outlines smaller than this are left out; near <x> <y>: only the outline nearest to this point of the sketch; aux: drawn as auxiliary lines)";

fn wrong(why: &str) -> String {
    format!("mesh.section: {why}. It is: {SECTION}")
}
fn cannot(why: &str) -> String {
    format!("mesh.section: {why}")
}

pub(crate) fn is_section(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("mesh.section")
}

/// such a line in the pair form: it goes through as it is, `Project::mesh_form` writes it out
pub(crate) fn section_line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

#[derive(Default)]
struct Ask {
    row: Option<String>,
    fit: Option<Fit>,
    within: Option<f64>,
    least: f64,
    near: Option<[f64; 2]>,
    aux: bool,
    /// the elements when they were found already: every one in the inner form of the sketch (curves .., circle ..)
    made: Vec<String>,
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let number = |i: usize| w.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite());
    let (mut a, mut i) = (Ask::default(), 1);
    while let Some(word) = w.get(i) {
        i += 1;
        match word.as_str() {
            "row" => {
                a.row = Some(w.get(i).ok_or_else(|| wrong("row needs the name of a mesh"))?.trim_matches('"').to_string());
                i += 1;
            }
            "fit" => {
                a.fit = Some(match w.get(i).map(String::as_str) {
                    Some("lines") => Fit::Lines,
                    Some("arcs") => Fit::Arcs,
                    Some("spline") => Fit::Spline,
                    _ => return Err(wrong("fit is lines, arcs or spline")),
                });
                i += 1;
            }
            "within" => {
                a.within = Some(number(i).filter(|v| *v > 0.0).ok_or_else(|| wrong("within needs a size in mm above 0"))?);
                i += 1;
            }
            "least" => {
                a.least = number(i).filter(|v| *v >= 0.0).ok_or_else(|| wrong("least needs a size in mm"))?;
                i += 1;
            }
            "near" => {
                a.near = Some([number(i), number(i + 1)].map(|v| v.unwrap_or(f64::NAN))).filter(|p| p[0].is_finite() && p[1].is_finite());
                if a.near.is_none() {
                    return Err(wrong("near needs a point of the sketch: x y"));
                }
                i += 2;
            }
            "aux" => a.aux = true,
            "as" => {
                while let Some(kind @ ("curves" | "circle")) = w.get(i).map(String::as_str) {
                    let from = i + 1;
                    i = from;
                    while number(i).is_some() {
                        i += 1;
                    }
                    a.made.push(format!("{kind} {}", w[from..i].join(" ")));
                }
                if a.made.is_empty() || i != w.len() {
                    return Err(wrong("behind as stand the elements that were found: curves .. or circle .., the last thing of the line"));
                }
            }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        }
    }
    Ok(a)
}

/// a millionth of a mm is far below what an STL file knows; a line of the log stays short
pub(crate) fn cut(v: f64) -> String {
    let s = format!("{:.6}", v + 0.0);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() { String::from("0") } else { s.to_string() }
}

fn text(d: &Drawn) -> String {
    let two = |p: &[f64; 2]| format!("{} {}", cut(p[0]), cut(p[1]));
    match d {
        Drawn::Circle(c, r) => format!("circle {} {}", two(c), cut(*r)),
        Drawn::Path { start, sides, closed } => {
            let mut s = format!("curves {} {}", u8::from(*closed), two(start));
            for x in sides {
                s += &match x {
                    Side::Line(p) => format!(" 1 {}", two(p)),
                    Side::Arc(p, b) => format!(" 2 {} {:.12}", two(p), b),
                    Side::Curve(c) => match c.ctrl() {
                        [_, a, b, p] => format!(" 4 {} {} {}", two(a), two(b), two(p)),
                        c => format!(" 1 {}", two(&c[c.len() - 1])),
                    },
                };
            }
            s
        }
    }
}

impl Project {
    fn mesh_places(&self) -> Places<'_> {
        Places { beside: self.imports.beside.as_deref(), program: self.imports.dir.as_deref() }
    }

    /// `stl.open` that was typed: the whole path of the file comes into the line
    pub(super) fn mesh_line(&self, cmd: &str) -> Result<String, String> {
        let args = pairs::tokens(cmd);
        let canon = open_line(args.get(1..).unwrap_or(&[]))?.canon;
        let given = file_of(&canon).ok_or("stl.open: the line cannot be read")?.to_string();
        Ok(match found(&given, self.mesh_places()).and_then(|p| std::path::absolute(p).ok()) {
            Some(p) => with_file(&canon, &p.to_string_lossy()),
            None => canon,
        })
    }

    // puts other paths into the rows and into the lines that made them
    fn mesh_paths(&mut self, new: &mut dyn FnMut(&str) -> Option<String>) {
        for n in &mut self.nodes {
            if let Kind::Mesh(u) = &mut n.kind {
                if let Some(p) = new(&u.file) {
                    u.file = p;
                }
            }
        }
        for l in &mut self.log {
            if let Some(p) = file_of(l).and_then(&mut *new) {
                *l = with_file(l, &p);
            }
        }
    }

    /// The paths as a file in `folder` keeps them (setting mesh.path), while `write` makes the text; then they are whole again
    pub(crate) fn meshes_kept_in<T>(app: &mut crate::app::App, folder: &Path, write: impl FnOnce(&mut crate::app::App) -> T) -> T {
        let how = app.set.s("mesh.path").to_string();
        let nodes: Vec<String> = app.project.nodes.iter().filter_map(|n| if let Kind::Mesh(u) = &n.kind { Some(u.file.clone()) } else { None }).collect();
        if nodes.is_empty() && !app.project.log.iter().any(|l| file_of(l).is_some()) {
            return write(app);
        }
        let log = app.project.log.clone();
        app.project.mesh_paths(&mut |p| Some(kept(p, folder, &how)));
        let out = write(app);
        app.project.log = log;
        let mut old = nodes.into_iter();
        for n in &mut app.project.nodes {
            if let Kind::Mesh(u) = &mut n.kind {
                u.file = old.next().unwrap_or_default();
            }
        }
        out
    }

    /// The project was read from a file in `folder`: its meshes are looked for from there, and the paths are whole from now on
    pub(crate) fn meshes_beside(&mut self, folder: &Path) {
        self.imports.beside = std::path::absolute(folder).ok();
        let (beside, program) = (self.imports.beside.clone(), self.imports.dir.clone());
        let places = Places { beside: beside.as_deref(), program: program.as_deref() };
        let whole = |p: &str| found(p, places).and_then(|p| std::path::absolute(p).ok()).map(|p| p.to_string_lossy().into_owned());
        self.mesh_paths(&mut |p| whole(p));
        for n in &mut self.nodes {
            if let Kind::Mesh(u) = &mut n.kind {
                (u.read, u.placed) = (read(&u.file, places), None);
            }
        }
        self.place_meshes();
    }

    pub(super) fn open_mesh(&mut self, file: &str, name: &str, scale: f64, exact: bool) -> Result<String, String> {
        let read = read(file, self.mesh_places());
        // (when a project is opened the row stands anyway: what was drawn over it needs only its name)
        if let (Err(e), false) = (&read, self.replaying) {
            return Err(format!("stl.open: {e}"));
        }
        let stem = file.rsplit(['/', '\\']).next().unwrap_or(file);
        let stem = crate::stepin::ascii(stem.rsplit_once('.').map_or(stem, |s| s.0));
        let name = match name.is_empty() {
            true => self.numbered(if stem.trim().is_empty() { "Mesh" } else { &stem }, &[]),
            false => self.given(name, exact, None),
        };
        let u = Underlay { file: file.to_string(), scale, read, placed: None };
        let words = u.words();
        self.nodes.push(Node { name: name.clone(), parent: self.home, kind: Kind::Mesh(Box::new(u)), shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![], folder: true, item: 0, hinge: None });
        Ok(format!("{name}: {words}"))
    }

    /// the pictures of the meshes at their places (called when the rows settle)
    pub(crate) fn place_meshes(&mut self) {
        let (beside, program) = (self.imports.beside.clone(), self.imports.dir.clone());
        for n in &mut self.nodes {
            if let Kind::Mesh(u) = &mut n.kind {
                if u.read.as_ref().is_err_and(|e| e == NOT_LOOKED) {
                    u.read = read(&u.file, Places { beside: beside.as_deref(), program: program.as_deref() });
                }
            }
        }
        for i in 0..self.nodes.len() {
            let pose = match &self.nodes[i].kind {
                Kind::Mesh(u) if u.read.is_ok() => self.pose_of(i),
                _ => continue,
            };
            if let Kind::Mesh(u) = &mut self.nodes[i].kind {
                if let (Ok(r), true) = (&u.read, u.placed.as_ref().is_none_or(|p| p.0 != pose)) {
                    u.placed = Some((pose, Arc::new(picture(&r.net, u.scale, &pose))));
                }
            }
        }
    }

    pub(crate) fn mesh_row(&self, i: usize) -> Option<&Underlay> {
        match &self.nodes.get(i)?.kind {
            Kind::Mesh(u) => Some(u),
            _ => None,
        }
    }

    /// what is drawn of a mesh
    pub(crate) fn mesh_shown(&self, i: usize) -> Option<&Arc<Part>> {
        self.mesh_row(i)?.placed.as_ref().map(|p| &p.1)
    }

    /// the triangles of a mesh in space, with the tree over them
    pub(crate) fn mesh_tree(&self, i: usize) -> Result<Arc<NetTree>, String> {
        let u = self.mesh_row(i).ok_or_else(|| format!("{} is no mesh", self.nodes[i].name))?;
        let r = u.read.as_ref().map_err(|why| format!("{} has no triangles: {why}", self.nodes[i].name))?;
        let pose = self.pose_of(i);
        if pose == (ID, [0.0; 3]) && u.scale == 1.0 {
            return Ok(r.tree.get_or_init(|| Arc::new(NetTree::new(r.net.clone()))).clone());
        }
        Ok(Arc::new(NetTree::new(self.mesh_net(u, r, &pose))))
    }

    fn mesh_net(&self, u: &Underlay, r: &Read, (t, s): &Pose) -> Net {
        let m = [0, 1, 2].map(|k| [t[0][k] * u.scale, t[1][k] * u.scale, t[2][k] * u.scale]);
        r.net.placed(*s, m)
    }

    fn mesh_named(&self, name: Option<&str>) -> Result<usize, String> {
        match name {
            Some(n) => {
                let i = self.find(n).map_err(|e| cannot(&e))?;
                match self.nodes[i].kind {
                    Kind::Mesh(_) => Ok(i),
                    _ => Err(cannot(&format!("{} is no mesh: the section of a part is drawn with the words of its faces and edges", self.nodes[i].name))),
                }
            }
            None => {
                let all: Vec<usize> = (0..self.nodes.len()).filter(|i| matches!(self.nodes[*i].kind, Kind::Mesh(_)) && self.visible(*i)).collect();
                match all[..] {
                    [i] => Ok(i),
                    [] => Err(cannot("there is no mesh: stl.open file \"boat.stl\" shows one")),
                    _ => Err(wrong("several meshes are shown: say which (row)")),
                }
            }
        }
    }

    /// `mesh.section` as the log keeps it: what the plane cuts is found here, and written into the line
    pub(super) fn mesh_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        if !a.made.is_empty() {
            return Ok((cmd.trim().to_string(), vec![]));
        }
        if !self.sketch_open() {
            return Err(cannot("no sketch is open: its plane is what cuts the mesh (sketch xy, or activate row \"Sketch.1\")"));
        }
        let i = self.mesh_named(a.row.as_deref())?;
        let name = &self.nodes[i].name;
        let (fit, tol) = (a.fit.unwrap_or(self.mesh_fit.0), a.within.unwrap_or(self.mesh_fit.1));
        let mut said = vec![];
        if a.fit.is_none() {
            said.push(format!("fit {}", word_of(fit)));
        }
        if a.within.is_none() {
            said.push(format!("within {tol}"));
        }
        let u = self.mesh_row(i).ok_or_else(|| cannot("no mesh"))?;
        let r = u.read.as_ref().map_err(|why| cannot(&format!("{name} has no triangles: {why}")))?;
        let net = self.mesh_net(u, r, &self.pose_of(i));
        // the plane of the sketch in space
        let f = self.doc_at(self.open).map_or(WORLD, |d| d.frame());
        let (t, s) = self.pose_of(self.open);
        let o = apply(&t, f.o);
        let (o, x, y) = ([0, 1, 2].map(|k| o[k] + s[k]), apply(&t, f.u), apply(&t, f.v));
        let mut lines = net.section(o, x, y, false);
        if lines.is_empty() {
            // (it stands on the plane)
            lines = net.section(o, x, y, true);
        }
        if lines.is_empty() {
            return Err(cannot(&format!("the plane of {} does not cut {name}", self.nodes[self.open].name)));
        }
        // the numbers of an STL file have 7 digits
        let size = net.bounds().map_or(1.0, |b| b.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs())));
        let near = (size * num!(relative.degenerate.stl_digits)).min(tol / 4.0);
        let span = |p: &[[f64; 2]]| {
            let b = p.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, q| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]);
            (b[2] - b[0]).max(b[3] - b[1])
        };
        let count = lines.len();
        lines.retain(|l| span(&l.points) >= a.least.max(tol));
        if let Some(q) = a.near {
            let far = |l: &cadaster_kernel::NetLine| l.points.iter().map(|p| (p[0] - q[0]).hypot(p[1] - q[1])).fold(f64::MAX, f64::min);
            lines.sort_by(|a, b| far(a).total_cmp(&far(b)));
            lines.truncate(1);
        }
        let (mut made, mut worst, mut sides, mut open) = (vec![], 0.0f64, 0, 0);
        for l in &lines {
            let Some(d) = fitted(&l.points, l.closed, fit, tol, near) else { continue };
            worst = l.points.iter().map(|p| d.off(*p)).fold(worst, f64::max);
            sides += d.sides();
            open += usize::from(!l.closed);
            made.push(text(&d));
        }
        if made.is_empty() {
            return Err(cannot(&format!("all {count} outlines are smaller than {}", crate::doc::short(a.least.max(tol)))));
        }
        said.push(format!("{} outline{} of {sides} elements, no point of the mesh farther than {} mm from them", made.len(), if made.len() == 1 { "" } else { "s" }, crate::doc::short((worst * 1e6).ceil() / 1e6)));
        if count > made.len() && a.near.is_none() {
            said.push(format!("{} smaller ones left out", count - made.len()));
        }
        if open > 0 {
            said.push(format!("! {open} not closed: the mesh has gaps there"));
        }
        let more = format!("{}{}", if a.least > 0.0 { format!(" least {}", a.least) } else { String::new() }, a.near.map_or(String::new(), |p| format!(" near {} {}", p[0], p[1])));
        Ok((format!("mesh.section row \"{name}\" fit {} within {tol}{more}{} as {}", word_of(fit), if a.aux { " aux" } else { "" }, made.join(" ")), said))
    }

    pub(super) fn mesh_run(&mut self, cmd: &str) -> Result<String, String> {
        let a = ask(&self.mesh_form(cmd)?.0)?;
        if !self.sketch_open() {
            return Err(cannot("no sketch is open"));
        }
        let all = self.draw_made(&a.made, a.aux).map_err(|e| cannot(&e))?;
        Ok(format!("section of {}: {all}", a.row.unwrap_or_default()))
    }

    /// draws elements that were found by a command into the open sketch: `curves ..` in the inner form, `circle x y r`. All or none
    pub(super) fn draw_made(&mut self, made: &[String], aux: bool) -> Result<String, String> {
        let was = self.nodes[self.open].kind.clone();
        let mut said = vec![];
        for m in made {
            // (a circle has a form in words, the inner form of an outline is taken as it is)
            let m = match m.strip_prefix("circle ").map(|r| r.split(' ').collect::<Vec<_>>()).as_deref() {
                Some([x, y, r]) => format!("circle at {x} {y} radius {r}"),
                _ => m.clone(),
            };
            match self.doc_mut().run(&format!("{m}{}", if aux { " aux" } else { "" })) {
                Ok(s) => said.push(s),
                Err(e) => {
                    self.nodes[self.open].kind = was;
                    return Err(e);
                }
            }
        }
        let n = said.len();
        said.truncate(3);
        let more = if n > 3 { format!("; and {} more", n - 3) } else { String::new() };
        Ok(self.show_drawn(format!("{}{more}", said.join("; "))))
    }
}

pub(crate) fn word_of(f: Fit) -> &'static str {
    match f {
        Fit::Lines => "lines",
        Fit::Arcs => "arcs",
        Fit::Spline => "spline",
    }
}

#[cfg(test)]
#[path = "underlay_tests.rs"]
mod tests;
