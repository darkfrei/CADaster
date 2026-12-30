// opening STEP files: the store of the files a project uses, what a file becomes in the tree,
// and the body of a part that was READ (its base is the solid of the file, not a sketch).
//
// How a project refers to a file: the first opening copies the file into the folder imports
// beside the program, named by the checksum of its bytes (imports/<16 hex>-<file name>), and the
// log names that copy. So a replay reads the very same bytes, whatever happens to the file the
// person picked; a copy that is gone or was changed is refused (the checksum is compared). Two
// projects that open one file share one copy. Nothing here deletes a copy.
//
// The kernel reads the file (cadaster_kernel::read_step_tree) and refuses it as a whole when it
// holds something the kernel cannot hold exactly. Nothing in this file depends on the list of
// surface kinds: a new kind comes through the same calls and gets its name from the kernel.
use crate::doc::short;
use crate::model::{Drill, Frame, How, Outline, Part, Shape, WORLD};
use crate::project::{Turn, ID};
use cadaster_kernel as kernel;
use kernel::{Body, Edge, Measured, Mesh, StepPart, StepRefusal, Surface};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

type V3 = [f64; 3];

// ---------------------------------------------------------------- the store

/// one STEP file that was read
pub struct Import {
    /// the plain name of the file, in letters the program can draw ("Luftduese-v2.step")
    pub file: String,
    /// how the log names its copy: imports/<checksum>-<file>
    pub stored: String,
    pub parts: Vec<Arc<ReadPart>>,
    nodes: Vec<kernel::StepNode>,
    roots: Vec<usize>,
    /// every use of a part with its place in the file (the tree laid flat)
    uses: Vec<(usize, [V3; 4])>,
    /// milliseconds: reading (text, solids and their check), making the triangles
    pub ms: [f64; 2],
}

/// one solid of a file: what the base of a part is
pub struct ReadPart {
    pub file: String,
    pub part: StepPart,
    pub uncertainty: f64,
    quality: [f64; 2],
    /// the part as it is drawn when nothing was changed, on the plane XY
    ready: Part,
    /// a gear: the blank under its teeth, on which later steps are done (addons/gears)
    pub(crate) gear: Option<Arc<crate::addons::gears::body::Core>>,
}

/// what a part whose body came out of a file (or was cut by such a body) carries besides
#[derive(Clone)]
pub struct Read {
    /// for every face and edge of the body its number in the file, when it is known
    pub faces: Vec<Option<u64>>,
    pub edges: Vec<Option<u64>>,
    /// the colours of single faces
    pub paint: Vec<Option<u32>>,
    pub volume: Result<Measured, String>,
    pub area: Result<Measured, String>,
    /// why the body is shown as its box (the kernel made no triangles of it)
    pub boxed: Option<String>,
    /// how exactly the file says its faces meet (mm): an export must state the same
    pub uncertainty: f64,
}

/// the files the project has opened, by the name of their copy
#[derive(Clone, Default)]
pub struct Store {
    /// the folder of the program; None: nothing is looked for there
    pub dir: Option<PathBuf>,
    /// false (a script without `files`): no copy is written, the file stays in memory only
    pub write: bool,
    seen: HashMap<String, Arc<Import>>,
    /// the folder of the project file, when it was read from one: meshes are looked for from there (underlay.rs)
    pub beside: Option<PathBuf>,
}

/// FNV-1a, 64 bits
pub fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

/// a name in letters the program can draw and a script can hold
pub fn ascii(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        match c {
            '\u{e4}' => out += "ae",
            '\u{f6}' => out += "oe",
            '\u{fc}' => out += "ue",
            '\u{c4}' => out += "Ae",
            '\u{d6}' => out += "Oe",
            '\u{dc}' => out += "Ue",
            '\u{df}' => out += "ss",
            '"' => out.push('\''),
            ';' => out.push(','),
            ' '..='~' => out.push(c),
            _ => out.push('_'),
        }
    }
    out.trim().to_string()
}

/// the name of a copy (imports/<16 hex>-<file>) with forward slashes; None: another path
fn stored_name(path: &str) -> Option<String> {
    let p = path.replace('\\', "/");
    let rest = p.strip_prefix("imports/")?;
    let (sum, file) = rest.split_once('-')?;
    (sum.len() == 16 && sum.chars().all(|c| c.is_ascii_hexdigit()) && !file.is_empty() && !file.contains('/')).then_some(p.clone())
}

/// the name without the ending .step or .stp
pub fn stem(file: &str) -> &str {
    let low = file.to_ascii_lowercase();
    for e in [".step", ".stp"] {
        if low.ends_with(e) && file.len() > e.len() {
            return &file[..file.len() - e.len()];
        }
    }
    file
}

impl Store {
    /// the file a command names: a copy of the store, or any file (then it is read, and copied
    /// into the store)
    pub fn take(&mut self, path: &str, quality: [f64; 2]) -> Result<Arc<Import>, String> {
        if let Some(stored) = stored_name(path) {
            return self.stored(&stored, quality);
        }
        let given = PathBuf::from(path);
        let mut tried = vec![given.clone()];
        if let (true, Some(d)) = (given.is_relative(), &self.dir) {
            tried.extend([d.join(&given), crate::places::step_files(d).join(&given)]);
        }
        let found = tried.iter().find(|p| p.is_file()).ok_or_else(|| format!("step.open: there is no file {path}"))?;
        let bytes = std::fs::read(found).map_err(|e| format!("step.open: {path} cannot be read: {e}"))?;
        let file = ascii(&found.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default());
        let stored = format!("imports/{:016x}-{file}", checksum(&bytes));
        let import = match self.seen.get(&stored) {
            Some(i) => i.clone(),
            None => Arc::new(Import::read(&bytes, &file, &stored, quality)?),
        };
        // only a file the kernel took is copied
        if let (true, Some(d)) = (self.write, &self.dir) {
            let to = d.join(&stored);
            if std::fs::read(&to).map_or(true, |have| have != bytes) {
                let _ = std::fs::create_dir_all(crate::places::imports(d));
                crate::keeping::write(&to, &bytes).map_err(|e| format!("step.open: the copy {} cannot be written: {e}", to.display()))?;
            }
        }
        self.seen.insert(stored, import.clone());
        Ok(import)
    }

    fn stored(&mut self, stored: &str, quality: [f64; 2]) -> Result<Arc<Import>, String> {
        if let Some(i) = self.seen.get(stored) {
            return Ok(i.clone());
        }
        let gone = |why: &str| format!("the project's copy {stored} {why}: put the file back into the folder imports beside the program and open the project again");
        let bytes = self.dir.as_ref().and_then(|d| std::fs::read(d.join(stored)).ok()).ok_or_else(|| gone("is missing"))?;
        let name = stored.trim_start_matches("imports/");
        if name[..16] != format!("{:016x}", checksum(&bytes)) {
            return Err(gone("was changed since it was opened"));
        }
        let import = Arc::new(Import::read(&bytes, &name[17..], stored, quality)?);
        self.seen.insert(stored.to_string(), import.clone());
        Ok(import)
    }
}

impl Import {
    fn read(bytes: &[u8], file: &str, stored: &str, quality: [f64; 2]) -> Result<Import, String> {
        let start = std::time::Instant::now();
        let mut tree = kernel::read_step_tree(bytes).map_err(|r| format!("{file} is not opened: {}", refusal_words(&r)))?;
        let read = start.elapsed().as_secs_f64() * 1e3;
        let uses = tree.flatten();
        let start = std::time::Instant::now();
        let uncertainty = tree.uncertainty;
        let parts = tree
            .parts
            .drain(..)
            .map(|part| {
                let ready = finish(&part.body, &WORLD, quality, Some((&part, None)), uncertainty);
                Arc::new(ReadPart { file: file.to_string(), part, uncertainty, quality, ready, gear: None })
            })
            .collect();
        Ok(Import { file: file.to_string(), stored: stored.to_string(), parts, nodes: tree.nodes, roots: tree.roots, uses, ms: [read, start.elapsed().as_secs_f64() * 1e3] })
    }

    /// true: the file holds one solid at one place
    pub fn single(&self) -> bool {
        self.uses.len() == 1
    }

    /// the rows the file becomes, parents before their children: the first one is the top row.
    /// One solid: one part row. Else an assembly row with the tree of the file under it: a use of
    /// a product that holds one solid and nothing else is a part row, any other one an assembly
    /// row with a part row per solid.
    pub fn rows(&self, assembly: bool, name: &str) -> Vec<Row> {
        if self.single() && !assembly {
            let (part, f) = self.uses[0];
            return vec![Row { name: name.to_string(), parent: None, turn: turn_of(&f[1], &f[2], &f[3]), shift: f[0], part: Some(part) }];
        }
        let mut out = vec![];
        if let [root] = self.roots[..] {
            let n = &self.nodes[root];
            out.push(Row { name: name.to_string(), parent: None, turn: turn_of(&n.x, &n.y, &n.z), shift: n.origin, part: None });
            self.inside(root, 0, &mut out);
        } else {
            out.push(Row { name: name.to_string(), parent: None, turn: ID, shift: [0.0; 3], part: None });
            for &r in &self.roots {
                self.node(r, 0, &mut out);
            }
        }
        out
    }

    fn node(&self, i: usize, parent: usize, out: &mut Vec<Row>) {
        let n = &self.nodes[i];
        let lone = n.children.is_empty() && n.parts.len() == 1;
        let solid = lone.then(|| self.parts[n.parts[0]].part.name.as_str()).unwrap_or("");
        let name = [n.name.as_str(), n.occurrence.as_str(), solid].iter().map(|s| ascii(s)).find(|s| !s.is_empty()).unwrap_or_else(|| String::from(if lone { "Part" } else { "Assembly" }));
        out.push(Row { name, parent: Some(parent), turn: turn_of(&n.x, &n.y, &n.z), shift: n.origin, part: lone.then(|| n.parts[0]) });
        if !lone {
            self.inside(i, out.len() - 1, out);
        }
    }

    fn inside(&self, i: usize, at: usize, out: &mut Vec<Row>) {
        let n = &self.nodes[i];
        for &p in &n.parts {
            let name = Some(ascii(&self.parts[p].part.name)).filter(|s| !s.is_empty()).unwrap_or_else(|| String::from("Part"));
            out.push(Row { name, parent: Some(at), turn: ID, shift: [0.0; 3], part: Some(p) });
        }
        for &c in &n.children {
            self.node(c, at, out);
        }
    }
}

/// a row to be made: where it hangs (a place in the same list), how it stands, and the solid it
/// shows (None: an assembly)
pub struct Row {
    pub name: String,
    pub parent: Option<usize>,
    pub turn: Turn,
    pub shift: V3,
    pub part: Option<usize>,
}

// the kernel gives where the axes go: they are the columns of the turn
fn turn_of(x: &V3, y: &V3, z: &V3) -> Turn {
    [0, 1, 2].map(|i| [x[i], y[i], z[i]])
}

// ---------------------------------------------------------------- refusals for people

/// what an entity of a file is, in plain words: the thing counted, and what is said about it
fn plain_kind(kind: &str) -> (&'static str, &'static str) {
    let table: &[(&str, &str, &str)] = &[
        ("TOROIDAL_SURFACE", "faces", "rounded edges are not read yet"),
        ("SPHERICAL_SURFACE", "faces", "ball faces and rounded corners are not read yet"),
        ("B_SPLINE_SURFACE", "faces", "free-form faces are not read yet"),
        ("BEZIER_SURFACE", "faces", "free-form faces are not read yet"),
        ("SURFACE_OF_REVOLUTION", "faces", "faces made by turning a curve of this kind are not read yet"),
        ("SURFACE_OF_LINEAR_EXTRUSION", "faces", "faces made by pulling a curve of this kind are not read yet"),
        ("OFFSET_SURFACE", "faces", "faces at a distance from another face are not read yet"),
        ("RECTANGULAR_TRIMMED_SURFACE", "faces", "cut-out pieces of a face are not read yet"),
        ("CYLINDRICAL_SURFACE", "faces", "round walls are not read yet"),
        ("CONICAL_SURFACE", "faces", "cones are not read yet"),
        ("B_SPLINE_CURVE", "edges", "free-form edges are not read yet"),
        ("BEZIER_CURVE", "edges", "free-form edges are not read yet"),
        ("ELLIPSE", "edges", "slanted cuts of round walls are not read yet"),
        ("TRIMMED_CURVE", "edges", "cut-out pieces of a curve are not read yet"),
        ("COMPOSITE_CURVE", "edges", "edges made of several curves are not read yet"),
        ("POLYLINE", "edges", "edges made of short lines are not read yet"),
        ("OFFSET_CURVE", "edges", "edges at a distance from another edge are not read yet"),
    ];
    table.iter().find(|t| kind.contains(t.0)).map_or(("times", "the program does not know this kind"), |t| (t.1, t.2))
}

/// one line for the person: which kinds are not read yet and how many the file holds, or what is
/// wrong with it
pub fn refusal_words(r: &StepRefusal) -> String {
    // the kernel ends such a refusal with "...: KIND xN, KIND xN"
    if let Some((_, list)) = r.text.split_once("unsupported in the solids: ") {
        let all: Vec<String> = list
            .split(", ")
            .filter_map(|one| {
                let (kind, n) = one.rsplit_once(" x")?;
                let n: usize = n.trim().parse().ok()?;
                let (what, words) = plain_kind(kind);
                let what = if n == 1 { &what[..what.len() - 1] } else { what };
                Some(format!("{}: {n} {what}: {words}", kind.split('+').next().unwrap_or(kind)))
            })
            .collect();
        if !all.is_empty() {
            return all.join("; ");
        }
    }
    if r.entity.is_none() && r.kind == "file" {
        return String::from("it holds no solid body (only surfaces, lines or nothing)");
    }
    if r.entity.is_none() && r.kind == "text" {
        return format!("it is not a STEP file, or a damaged one: {}", r.text);
    }
    let at = r.entity.map_or(String::new(), |e| format!("#{e} "));
    format!("{at}{} {}", r.kind, r.text)
}

fn plain_refusal(r: kernel::Refusal) -> &'static str {
    match r {
        kernel::Refusal::Unsupported => "one of its faces has a shape that the program cannot draw",
        kernel::Refusal::BrokenModel => "its faces do not close",
        _ => "the kernel refused it",
    }
}

// ---------------------------------------------------------------- the body as it is drawn

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// a box that surely holds the body, from its edges alone (used for the fineness of the triangles
/// and for the dashed box of a body without them)
fn extent(b: &Body) -> [V3; 2] {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let mut take = |p: V3, r: V3| {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i] - r[i].abs());
            hi[i] = hi[i].max(p[i] + r[i].abs());
        }
    };
    b.vertices.iter().for_each(|p| take(*p, [0.0; 3]));
    for e in &b.edges {
        match e {
            Edge::Circle { center, axis, radius, .. } | Edge::Arc { center, axis, radius, .. } => take(*center, [0, 1, 2].map(|i| radius * (1.0 - axis[i] * axis[i]).max(0.0).sqrt())),
            Edge::Ellipse { center, major, minor, .. } | Edge::EllipseArc { center, major, minor, .. } => take(*center, [0, 1, 2].map(|i| major[i].hypot(minor[i]))),
            Edge::Spline { curve, .. } => curve.points.iter().for_each(|p| take(*p, [0.0; 3])),
            Edge::Parabola { apex, .. } => take(*apex, [0.0; 3]),
            _ => {}
        }
    }
    if lo[0] > hi[0] { [[-0.5; 3], [0.5; 3]] } else { [lo, hi] }
}

fn chord_of(b: &Body, quality: [f64; 2]) -> f64 {
    let [lo, hi] = extent(b);
    let size = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt();
    (size * quality[0]).max(quality[1])
}

fn rgb(c: [f64; 3]) -> u32 {
    c.iter().fold(0, |n, v| n << 8 | (v.clamp(0.0, 1.0) * 255.0).round() as u32)
}

/// the surface of a face as a text that is the same for the same surface (to a millionth of a
/// mm): a plane by its normal and distance, a cylinder by its axis line and radius, so that the
/// point the kernel happens to hold them by does not matter
fn surface_text(b: &Body, face: usize) -> String {
    let surface = match &b.faces[face].surface {
        Surface::Plane { origin, normal } => format!("plane {normal:.6?} {:.6}", dot(*origin, *normal)),
        Surface::Cylinder { origin, axis, radius } => {
            let along = dot(*origin, *axis);
            let foot = [0, 1, 2].map(|i| origin[i] - axis[i] * along);
            format!("cylinder {axis:.6?} {foot:.6?} {radius:.6}")
        }
        other => format!("{other:.6?}"),
    };
    format!("{surface}{}", b.faces[face].outward).replace("-0.000000", "0.000000")
}

/// the square of the distance of a point from a triangle
fn off_triangle(p: V3, [a, b, c]: [V3; 3]) -> f64 {
    let sub = |x: V3, y: V3| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
    // how far the point is from the side from x to y
    let side = |x: V3, y: V3| {
        let d = sub(y, x);
        let t = (dot(sub(p, x), d) / dot(d, d).max(num!(guard.division.mesh))).clamp(0.0, 1.0);
        let q = sub(sub(p, x), d.map(|v| v * t));
        dot(q, q)
    };
    let (u, v, w) = (sub(b, a), sub(c, a), sub(p, a));
    let (uu, uv, vv, wu, wv) = (dot(u, u), dot(u, v), dot(v, v), dot(w, u), dot(w, v));
    let det = uu * vv - uv * uv;
    if det > num!(relative.degenerate.round) * uu * vv {
        let (s, t) = ((vv * wu - uv * wv) / det, (uu * wv - uv * wu) / det);
        if s >= 0.0 && t >= 0.0 && s + t <= 1.0 {
            let q = [0, 1, 2].map(|i| w[i] - u[i] * s - v[i] * t);
            return dot(q, q);
        }
    }
    side(a, b).min(side(b, c)).min(side(c, a))
}

/// the triangles of one face by the cubes of space their boxes reach (with `near` around them),
/// so that a point is compared only with the triangles that can be near it
struct Grid {
    lo: V3,
    size: f64,
    cells: HashMap<[i64; 3], Vec<u32>>,
    /// triangles over very many cubes: they are always asked
    wide: Vec<u32>,
}

impl Grid {
    fn new(l: &[[V3; 3]], near: f64) -> Grid {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in l.iter().flatten() {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let long = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max);
        let size = (long / (l.len() as f64).sqrt().max(1.0)).max(num!(relative.factor_on_tolerance.exchange_new) * near).max(num!(length.smallest_size.solids));
        // a hair more than `near`: the rounding of off_triangle must not decide who is asked
        let far = (0..3).map(|k| lo[k].abs().max(hi[k].abs())).fold(0.0, f64::max);
        let room = near * (1.0 + num!(length.lies_on.model)) + num!(length.lies_on.sheet_app) * (1.0 + far);
        let mut g = Grid { lo, size, cells: HashMap::new(), wide: vec![] };
        for (i, t) in l.iter().enumerate() {
            let a = g.cell([0, 1, 2].map(|k| t.iter().map(|p| p[k]).fold(f64::MAX, f64::min) - room));
            let b = g.cell([0, 1, 2].map(|k| t.iter().map(|p| p[k]).fold(f64::MIN, f64::max) + room));
            if (0..3).map(|k| (b[k] - a[k] + 1) as f64).product::<f64>() > num!(samples.grid.exchange_new) {
                g.wide.push(i as u32);
                continue;
            }
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        g.cells.entry([x, y, z]).or_default().push(i as u32);
                    }
                }
            }
        }
        g
    }

    fn cell(&self, p: V3) -> [i64; 3] {
        [0, 1, 2].map(|k| ((p[k] - self.lo[k]) / self.size).floor() as i64)
    }

    /// does one of the triangles (the list the grid was made of) lie this near to the point
    fn holds(&self, l: &[[V3; 3]], p: V3, near: f64) -> bool {
        self.cells.get(&self.cell(p)).into_iter().flatten().chain(&self.wide).any(|i| off_triangle(p, l[*i as usize]) <= near * near)
    }
}

// For every face of a changed body the face of the file it is a piece of: among the faces of
// the file on the same surface, the one whose triangles hold most of the new face (by area);
// none when the new face lies on none of them (the floor of a pocket that happens to be level
// with another face). `old`: the triangles of the body of the file, `new`: of the changed one;
// without them a surface must have one face only. This is the one place to take a face map of
// the kernel, once it gives one.
fn traced(was: &Body, old: &Mesh, now: &Body, new: &Mesh, near: f64) -> Vec<Option<usize>> {
    let mut on: HashMap<String, Vec<usize>> = HashMap::new();
    for i in 0..was.faces.len() {
        on.entry(surface_text(was, i)).or_default().push(i);
    }
    let mut old_of = vec![vec![]; was.faces.len()];
    for (t, f) in old.triangles.iter().zip(&old.face_of) {
        old_of[*f as usize].push(t.map(|i| old.points[i as usize]));
    }
    let same: Vec<Option<&Vec<usize>>> = (0..now.faces.len()).map(|i| on.get(&surface_text(now, i))).collect();
    let mut grids: Vec<Option<Grid>> = old_of.iter().map(|_| None).collect();
    let mut held: Vec<HashMap<usize, f64>> = vec![HashMap::new(); now.faces.len()];
    for (t, f) in new.triangles.iter().zip(&new.face_of) {
        let f = *f as usize;
        let Some(candidates) = same[f] else { continue };
        let p = t.map(|i| new.points[i as usize]);
        let middle = [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
        let (u, v) = ([0, 1, 2].map(|k| p[1][k] - p[0][k]), [0, 1, 2].map(|k| p[2][k] - p[0][k]));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if let Some(of) = candidates.iter().find(|c| grids[**c].get_or_insert_with(|| Grid::new(&old_of[**c], near)).holds(&old_of[**c], middle, near)) {
            *held[f].entry(*of).or_insert(0.0) += dot(n, n).sqrt();
        }
    }
    (0..now.faces.len())
        .map(|i| match same[i] {
            // a body without triangles
            Some(c) if old.triangles.is_empty() || new.triangles.is_empty() => (c.len() == 1).then(|| c[0]),
            _ => held[i].iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).map(|m| *m.0),
        })
        .collect()
}

/// the same by comparing every triangle with every other: what `traced` must give
#[cfg(test)]
fn traced_all_pairs(was: &Body, old: &Mesh, now: &Body, new: &Mesh, near: f64) -> Vec<Option<usize>> {
    let mut on: HashMap<String, Vec<usize>> = HashMap::new();
    for i in 0..was.faces.len() {
        on.entry(surface_text(was, i)).or_default().push(i);
    }
    let mut old_of = vec![vec![]; was.faces.len()];
    for (t, f) in old.triangles.iter().zip(&old.face_of) {
        old_of[*f as usize].push(t.map(|i| old.points[i as usize]));
    }
    let same: Vec<Option<&Vec<usize>>> = (0..now.faces.len()).map(|i| on.get(&surface_text(now, i))).collect();
    let mut held: Vec<HashMap<usize, f64>> = vec![HashMap::new(); now.faces.len()];
    for (t, f) in new.triangles.iter().zip(&new.face_of) {
        let f = *f as usize;
        let Some(candidates) = same[f] else { continue };
        let p = t.map(|i| new.points[i as usize]);
        let middle = [0, 1, 2].map(|k| (p[0][k] + p[1][k] + p[2][k]) / 3.0);
        let (u, v) = ([0, 1, 2].map(|k| p[1][k] - p[0][k]), [0, 1, 2].map(|k| p[2][k] - p[0][k]));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        if let Some(of) = candidates.iter().find(|c| old_of[**c].iter().any(|t| off_triangle(middle, *t) <= near * near)) {
            *held[f].entry(*of).or_insert(0.0) += dot(n, n).sqrt();
        }
    }
    (0..now.faces.len())
        .map(|i| match same[i] {
            // a body without triangles
            Some(c) if old.triangles.is_empty() || new.triangles.is_empty() => (c.len() == 1).then(|| c[0]),
            _ => held[i].iter().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(a.0))).map(|m| *m.0),
        })
        .collect()
}

/// the body on its plane as the program draws and measures it. `file`: the solid of the file it
/// came from, and whether it is still that solid as it was (its faces in the same order)
fn finish(body: &Body, frame: &Frame, quality: [f64; 2], file: Option<Source>, uncertainty: f64) -> Part {
    let chord = chord_of(body, quality);
    // (a gear with slanted teeth has screw walls; for every other body this is mesh_checked_rel)
    let made = kernel::mesh_with_screws(body, chord, num!(mesh.heuristic.mesh_mesh_rel));
    part_of(body, made.map_err(plain_refusal), num!(mesh.heuristic.exchange_finish) * chord, frame, file, uncertainty)
}

/// the solid of the file a body came from; with a changed body, what its faces are compared
/// with (the body of the file as it would stand now, and its triangles)
type Source<'a> = (&'a StepPart, Option<(&'a Body, &'a Mesh)>);

fn part_of(body: &Body, made: Result<Mesh, &'static str>, near: f64, frame: &Frame, file: Option<Source>, uncertainty: f64) -> Part {
    // nothing to compare with: the body is still the one of the file, its faces in the same order
    let whole = file.is_some_and(|f| f.1.is_none() && f.0.faces.len() == body.faces.len());
    let (faces, paint) = match file {
        None => (vec![None; body.faces.len()], vec![None; body.faces.len()]),
        Some((p, old)) => {
            let from: Vec<Option<usize>> = match old {
                _ if whole => (0..body.faces.len()).map(Some).collect(),
                Some((was, mesh)) => traced(was, mesh, body, made.as_ref().unwrap_or(&Mesh::default()), near),
                None => vec![None; body.faces.len()],
            };
            let colour: HashMap<usize, u32> = p.face_colours.iter().map(|(f, c)| (f.0 as usize, rgb(*c))).collect();
            (from.iter().map(|f| f.and_then(|f| p.faces.get(f).copied())).collect(), from.iter().map(|f| f.and_then(|f| colour.get(&f).copied())).collect())
        }
    };
    let edges = match file {
        Some((p, _)) if whole && p.edges.len() == body.edges.len() => p.edges.iter().map(|e| Some(*e)).collect(),
        _ => vec![None; body.edges.len()],
    };
    let measured = |m: Result<Measured, kernel::Refusal>| m.map_err(|e| plain_refusal(e).to_string());
    let mut read = Read { faces, edges, paint, volume: measured(body.volume_measured()), area: measured(body.area_measured()), boxed: None, uncertainty };
    let mut mesh = made.unwrap_or_else(|why| {
        read.boxed = Some(why.to_string());
        box_mesh(extent(body))
    });
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in &mesh.points {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let mut normals = crate::model::normals_sorted(&mesh);
    // a flat face knows its normal exactly (its thin triangles do not)
    for (n, f) in normals.iter_mut().zip(&mesh.face_of) {
        if let Surface::Plane { normal, .. } = &body.faces[*f as usize].surface {
            *n = [normal.map(|v| v as f32); 3];
        }
    }
    let middle = [0, 1, 2].map(|i| (lo[i] + hi[i]) / 2.0);
    let mut part = Part {
        points: std::mem::take(&mut mesh.points),
        triangles: mesh.triangles,
        normals,
        face_of: mesh.face_of,
        edges: mesh.edges,
        seams: Default::default(),
        folds: Default::default(),
        sorted: Default::default(),
        screen: Default::default(),
        ridges: vec![],
        volume: read.volume.as_ref().map_or(f64::NAN, |m| m.value),
        faces: body.faces.len(),
        holes: 0,
        not_cut: None,
        tools_failed: false,
        idle: vec![],
        notes: Default::default(),
        undrilled: None,
        middle,
        reach: (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt() / 2.0,
        step: String::new(),
        solid: body.clone(),
        base: WORLD,
        flat: None,
        read: Some(Arc::new(read)),
        rounds: vec![],
    };
    part.stand_on(frame);
    part
}

// the twelve edges of a box; no triangles
fn box_mesh([lo, hi]: [V3; 2]) -> Mesh {
    let points = (0..8).map(|k| [0, 1, 2].map(|i| if k >> i & 1 == 1 { hi[i] } else { lo[i] })).collect();
    let edges = (0..8u32).flat_map(|k| (0..3).filter(move |i| k >> i & 1 == 0).map(move |i| vec![k, k | 1 << i])).collect();
    Mesh { points, triangles: vec![], face_of: vec![], edges }
}

// ---------------------------------------------------------------- the words about a read part

impl Read {
    /// volume and area as the program says them, or why there is no number
    pub fn measures(&self) -> String {
        let line = |what: &str, unit: &str, m: &Result<Measured, String>| match m {
            Ok(m) => format!("{what} {:.3} {unit}", m.value),
            Err(e) => format!("the {what} cannot be measured ({e})"),
        };
        let mut out = format!("{}, {}", line("volume", "mm3", &self.volume), line("area", "mm2", &self.area));
        if let Ok(m) = &self.volume {
            if m.closing > num!(relative.result_check.exchange_combined_well) * m.value.abs() {
                out += &format!(" (the file's faces do not meet exactly: +- {} mm3)", if m.closing >= num!(output.rounding.exchange_measures) { format!("{:.3}", m.closing) } else { format!("{:.1e}", m.closing) });
            }
        }
        out
    }
}

/// a surface in words: the kind the kernel names, with its size
fn surface_words(s: &Surface) -> String {
    match s {
        Surface::Plane { .. } => String::from("flat"),
        Surface::Cylinder { radius, .. } => format!("cylinder r {}", short(*radius)),
        Surface::Cone { half_angle, .. } => format!("cone {} deg", short(half_angle.to_degrees() * 2.0)),
        Surface::Spline { .. } => String::from("free-form"),
        // a kind this file does not know: its name in the kernel ("Torus { .. }")
        other => format!("{other:?}").split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or("curved").to_lowercase(),
    }
}

fn curve_words(e: &Edge) -> String {
    match e {
        Edge::Line { .. } => String::from("line"),
        Edge::Circle { radius, .. } => format!("circle r {}", short(*radius)),
        Edge::Arc { radius, .. } => format!("arc r {}", short(*radius)),
        Edge::Ellipse { major, minor, .. } | Edge::EllipseArc { major, minor, .. } => format!("ellipse {} x {}", short(dot(*major, *major).sqrt()), short(dot(*minor, *minor).sqrt())),
        other => format!("{other:?}").split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or("curve").to_lowercase(),
    }
}

/// "face #1234 (cylinder r 5)"; None: not a part that was read
pub fn face_words(p: &Part, face: usize) -> Option<String> {
    let r = p.read.as_ref()?;
    let kind = surface_words(&p.solid.faces.get(face)?.surface);
    Some(match r.faces.get(face).copied().flatten() {
        Some(id) => format!("face #{id} ({kind})"),
        None => format!("face ({kind}; not a face of the file)"),
    })
}

/// "edge #77 (circle r 5), 31.416 mm"
pub fn edge_words(p: &Part, edge: usize) -> Option<String> {
    let r = p.read.as_ref()?;
    if let Some(why) = &r.boxed {
        return Some(format!("only the box of the body is shown: {why}"));
    }
    let id = r.edges.get(edge).copied().flatten().map_or(String::new(), |id| format!(" #{id}"));
    Some(format!("edge{id} ({}), {} mm", curve_words(p.solid.edges.get(edge)?), short(p.edge_facts(edge).0)))
}

impl ReadPart {
    /// the base of a part that a tool of the program makes as a whole and with free-form walls (a vase): held like the solid
    /// of a file, so that later steps, cuts and holes go the way that is checked for such walls
    pub(crate) fn made(name: &str, body: Body, volume: f64, uncertainty: f64, quality: [f64; 2]) -> Arc<ReadPart> {
        let ready = finish(&body, &WORLD, quality, None, uncertainty);
        let part = StepPart { body, brep: 0, name: name.to_string(), faces: vec![], edges: vec![], vertices: vec![], seams: vec![], colour: None, face_colours: vec![], volume, angle_unit: None, spline_conics: vec![] };
        Arc::new(ReadPart { file: name.to_string(), part, uncertainty, quality, ready, gear: None })
    }

    /// a gear that came out of a full file, with the blank under its teeth
    pub(crate) fn with_blank(read: &ReadPart, core: crate::addons::gears::body::Core) -> Arc<ReadPart> {
        Arc::new(ReadPart { file: read.file.clone(), part: read.part.clone(), uncertainty: read.uncertainty, quality: read.quality, ready: read.ready.clone(), gear: Some(Arc::new(core)) })
    }

    /// the same for a gear with its teeth, and the blank under them
    pub(crate) fn made_gear(name: &str, body: Body, volume: f64, uncertainty: f64, quality: [f64; 2], core: crate::addons::gears::body::Core) -> Arc<ReadPart> {
        let made = ReadPart::made(name, body, volume, uncertainty, quality);
        // (just made: nobody else holds it)
        Arc::new(ReadPart { gear: Some(Arc::new(core)), ..Arc::try_unwrap(made).unwrap_or_else(|_| unreachable!("just made")) })
    }

    /// the part as it is drawn when nothing was changed, on the plane XY
    pub(crate) fn drawn(&self) -> &Part {
        &self.ready
    }

    /// the line of the history: what the part is made from
    pub fn line(&self) -> String {
        if self.file.starts_with("loft ") || self.file.starts_with("sweep ") || self.file.starts_with("recognised ") {
            return self.file.clone();
        }
        format!("STEP: {}, {} faces", self.file, self.part.faces.len())
    }

    pub fn colour(&self) -> Option<u32> {
        self.part.colour.map(rgb)
    }
}

// ---------------------------------------------------------------- changes of a read body

/// the part from the solid of the file and the sketches, the mirror, the tools and the holes that
/// change it. Every change is tried with the kernel; what the kernel refuses is refused here with
/// its reason, and what it makes is checked before it is taken.
#[allow(clippy::too_many_arguments)]
pub fn build(read: &ReadPart, frame: &Frame, shapes: &[Shape], quality: [f64; 2], drills: &[Drill], tools: crate::project::Tools, mirror: Option<(V3, V3)>) -> Result<Part, String> {
    if shapes.is_empty() && drills.is_empty() && tools.is_empty() && mirror.is_none() && quality == read.quality {
        let mut p = read.ready.clone();
        p.stand_on(frame);
        return Ok(p);
    }
    if let Some(g) = &read.gear {
        return g.build(read, frame, shapes, quality, drills, tools, mirror);
    }
    let mut notes = crate::combining::Notes::default();
    let (mut body, rounds) = raw_plain(&read.part.body, frame, shapes, quality, &mut notes)?;
    if let Some((at, normal)) = mirror {
        body = body.mirrored(at, normal).map_err(|e| format!("this body cannot be mirrored: {}", crate::model::why(e)))?;
    }
    let made = crate::model::cut_by_others(&mut body, frame, tools, drills, true, quality, true);
    let (holes, not_cut) = (made.holes, made.not_cut);
    notes.tried = made.tried;
    let same = shapes.is_empty() && !made.changed;
    // the faces of a changed body are compared with the body of the file, mirrored when the
    // part is
    let mirrored = match mirror {
        Some((at, normal)) if !same => read.part.body.mirrored(at, normal).ok(),
        _ => None,
    };
    let was = mirrored.as_ref().unwrap_or(&read.part.body);
    // (a body the program made itself, a vase, has no numbers and no colours of a file: nothing to compare)
    let traces = !read.part.faces.is_empty() || !read.part.face_colours.is_empty();
    let old = (!same && traces).then(|| was.mesh_checked_rel(chord_of(was, quality), num!(mesh.heuristic.mesh_mesh_rel)).unwrap_or_default());
    let file = (same || traces).then(|| (&read.part, old.as_ref().map(|m| (was, m))));
    // (a kept tool out of a file may say it less exactly)
    let uncertainty = shapes.iter().filter_map(|s| s.joined.as_ref()?.loose).fold(read.uncertainty, f64::max);
    let mut p = finish(&body, frame, quality, file, uncertainty);
    if let (false, Some(why), None) = (shapes.is_empty(), p.read.as_ref().and_then(|r| r.boxed.clone()), read.ready.read.as_ref().and_then(|r| r.boxed.as_ref())) {
        return Err(format!("refused: the changed body cannot be drawn: {why}"));
    }
    (p.holes, p.not_cut, p.rounds) = (holes, not_cut, rounds);
    (p.tools_failed, p.undrilled, p.idle, p.notes) = (made.tools_failed, made.whole, made.idle, notes);
    Ok(p)
}

/// the body of the file with the steps of its history on it, and what the fillets became: before
/// the mirror and before what other parts do to it (as model::raw)
pub(crate) fn raw(read: &ReadPart, frame: &Frame, shapes: &[Shape], quality: [f64; 2]) -> Result<(Body, Vec<crate::fillet::Round>), String> {
    match &read.gear {
        Some(g) => g.lay(&read.part.body, frame, shapes, quality, &mut Default::default()).map(|l| (l.0, l.2)),
        None => raw_plain(&read.part.body, frame, shapes, quality, &mut Default::default()),
    }
}

/// the steps laid on this body, and what each of them did
pub(crate) fn raw_plain(on: &Body, frame: &Frame, shapes: &[Shape], quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<(Body, Vec<crate::fillet::Round>), String> {
    let mut body = on.clone();
    let mut rounds = vec![];
    for s in shapes {
        if let Some(r) = &s.round {
            rounds.push(crate::fillet::lay(&mut body, frame, r, s.step).map_err(|e| format!("fillet (step {}): {e}", s.step + 1))?);
            continue;
        }
        if let Some(b) = &s.bevel {
            rounds.push(crate::fillet::lay_chamfer(&mut body, frame, b, s.step).map_err(|e| format!("chamfer (step {}): {e}", s.step + 1))?);
            continue;
        }
        if let Some(g) = &s.gone {
            let r = crate::deleting::lay(&mut body, frame, g, s.step, &mut rounds).map_err(|e| format!("delete face (step {}): {e}", s.step + 1))?;
            rounds.push(r);
            continue;
        }
        if let Some(m) = &s.shift {
            rounds.push(crate::shifting::lay(&mut body, frame, m, s.step).map_err(|e| format!("move face (step {}): {e}", s.step + 1))?);
            continue;
        }
        if let Some(j) = &s.joined {
            crate::project::lay_joined(&mut body, frame, j, s.step, quality, notes).map_err(|e| format!("{} (step {}): {e}", crate::project::joined_words(j.how, &j.name, j.places.len()), s.step + 1))?;
            continue;
        }
        if s.outlines.is_empty() {
            return Err(String::from("nothing to extrude: draw a closed outline first"));
        }
        let s = &*crate::pulling::right_through(&body, frame, s);
        if s.anywhere && s.how == How::Pull {
            body = crate::pulling::free_step(&body, frame, s, true, quality, notes)?;
            continue;
        }
        if s.how == How::Turn {
            body = crate::model::turned_step(&body, frame, s, true, quality, notes)?;
            continue;
        }
        if !s.pieces.is_empty() {
            for p in &s.pieces {
                let made = changed_by_region(&body, frame, s, p, quality, notes)?;
                notes.look(s.step, &p.outer.0, s.cut, &body, &made);
                body = made;
            }
            if s.over {
                notes.over.push(s.step);
            }
            continue;
        }
        for (k, o) in s.outlines.iter().enumerate() {
            body = match changed(&body, frame, s, o, quality) {
                // over the edge of the face: as in model.rs
                Err(e) if e == AT_EDGE => {
                    let made = changed_by_region(&body, frame, s, &crate::model::whole_piece(s, k), quality, notes)?;
                    notes.look(s.step, o, s.cut, &body, &made);
                    notes.over.push(s.step);
                    made
                }
                other => other?,
            };
        }
    }
    Ok((body, rounds))
}

/// a body made with a tool or a base that came from a file
pub fn foreign(body: &Body, frame: &Frame, quality: [f64; 2], uncertainty: f64) -> Part {
    finish(body, frame, quality, None, uncertainty)
}

/// what `changed` says of an outline at the edge of its face: it goes the way of a region then
const AT_EDGE: &str = "refused: the outline must lie inside one flat face of the part, clear of its edges";

// one outline of a sketch on a face: material added or cut. The kernel works along Z, so the body
// is turned onto the plane of the sketch and back (not when it lies that way already)
fn changed(body: &Body, frame: &Frame, s: &Shape, o: &Outline, quality: [f64; 2]) -> Result<Body, String> {
    match s.how {
        How::Pull => {}
        How::Chamfer => return Err(String::from("refused: the cone cut looks for free room only between the edges it knows; on a part read from a STEP file that is not proven yet")),
        _ => return Err(String::from("on a part read from a STEP file a sketch can only be pulled straight")),
    }
    if s.angle < 0.0 {
        return Err(String::from("refused: a draft that widens is not proven yet on a part read from a STEP file"));
    }
    // the flat face the sketch lies on; its exact normal decides how the body is turned (the plane
    // of the sketch came from the picture and is a hair off, the kernel wants the faces it works on
    // square to Z to the last digit)
    let base = |v: V3| [dot(v, frame.u), dot(v, frame.v), dot(v, frame.n)];
    let (at, n) = (base([0, 1, 2].map(|i| s.frame.o[i] - frame.o[i])), base(s.frame.n));
    let normal = body
        .faces
        .iter()
        .find_map(|f| match &f.surface {
            Surface::Plane { origin, normal } if dot(*normal, n) > 1.0 - num!(angle.parallel.round) && dot([0, 1, 2].map(|i| at[i] - origin[i]), *normal).abs() < num!(length.lies_on.model_side_along) => Some(*normal),
            _ => None,
        })
        .ok_or("the outline does not lie on a flat face of this part")?;
    let turn = normal[0].abs() > num!(iterate.integral.exchange_changed) || normal[1].abs() > num!(iterate.integral.exchange_changed);
    let on = if turn {
        let n = [0, 1, 2].map(|i| frame.u[i] * normal[0] + frame.v[i] * normal[1] + frame.n[i] * normal[2]);
        let k = dot(s.frame.u, n);
        let u = [0, 1, 2].map(|i| s.frame.u[i] - n[i] * k);
        let l = dot(u, u).sqrt();
        let u = u.map(|x| x / l);
        Frame { o: s.frame.o, u, v: [n[1] * u[2] - n[2] * u[1], n[2] * u[0] - n[0] * u[2], n[0] * u[1] - n[1] * u[0]], n }
    } else {
        *frame
    };
    let mut b = if turn { moved(body, frame, &on)? } else { body.clone() };
    if turn {
        // the kernel asks whether an axis is upright with == 0: a turn leaves 1e-17 there
        for f in &mut b.faces {
            if let Surface::Plane { normal: a, .. } | Surface::Cylinder { axis: a, .. } | Surface::Cone { axis: a, .. } = &mut f.surface {
                a.iter_mut().filter(|x| x.abs() < num!(iterate.integral.exchange_changed_2)).for_each(|x| *x = 0.0);
            }
        }
    }
    // the room of the sketch: nothing of the body may lie in the way
    let mesh = body.mesh_checked_rel(chord_of(body, quality), num!(mesh.heuristic.mesh_mesh_rel)).map_err(|e| format!("refused: {}", plain_refusal(e)))?;
    let local = |p: V3| {
        let q = frame.at(p[0], p[1], p[2]);
        let d = [0, 1, 2].map(|i| q[i] - s.frame.o[i]);
        [dot(d, s.frame.u), dot(d, s.frame.v), dot(d, s.frame.n)]
    };
    let hair = num!(length.lies_on.model) * (1.0 + s.height.abs());
    // no edge of the body may run through the outline where it stands, and it stands on the face
    // (the kernel takes a curved edge of a file for the line between its ends)
    let edges = Mesh { points: mesh.points.clone(), triangles: mesh.edges.iter().flat_map(|e| e.windows(2).map(|s| [s[0], s[1], s[1]])).collect(), ..Mesh::default() };
    let shape = polygon(o);
    let stands = mesh.triangles.iter().any(|t| {
        let c = t.map(|i| local(mesh.points[i as usize]));
        c.iter().all(|p| p[2].abs() < num!(length.lies_on.model_side_along)) && holds(&c.map(|p| [p[0], p[1]]), shape[0])
    });
    if !stands || in_the_way(&edges, &local, &shape, [-num!(length.lies_on.model_side_along), num!(length.lies_on.model_side_along)]) {
        return Err(String::from(AT_EDGE));
    }
    let slab = if s.cut { [-s.height - hair, -hair] } else { [hair, s.height + hair] };
    if in_the_way(&mesh, &local, &shape, slab) {
        return Err(String::from(if s.cut { "refused: the cut would come out of the part, or into a hole or another face of it" } else { "refused: the new material would run into another face of the part" }));
    }
    let (outline, at) = crate::model::into_base(o, &s.frame, &on);
    let face = b.face_at(at).ok_or("refused: the kernel finds no flat face there")?;
    let made = match (s.cut, s.angle == 0.0) {
        (true, true) => b.pocket(face, &outline, s.height),
        (false, true) => b.boss(face, &outline, s.height),
        (true, false) => b.pocket_tapered(face, &outline, s.height, s.angle),
        (false, false) => b.boss_tapered(face, &outline, s.height, s.angle),
    };
    made.map_err(crate::model::why)?;
    let b = if turn { moved(&b, &on, frame)? } else { b };
    let want = (s.angle == 0.0).then(|| crate::model::area(o) * s.height * if s.cut { -1.0 } else { 1.0 });
    sound(body, &b, want)?;
    Ok(b)
}

// a region with holes, or at the border of its face, added to a body of a file or cut out of it: the tool stands on the
// plane of the sketch, wherever that looks, and the result is checked like any body combined of two
fn changed_by_region(body: &Body, frame: &Frame, s: &Shape, p: &crate::model::FacePiece, quality: [f64; 2], notes: &mut crate::combining::Notes) -> Result<Body, String> {
    if s.how != How::Pull {
        return Err(String::from("on a part read from a STEP file a sketch can only be pulled straight"));
    }
    let tool = moved(&crate::model::piece_noted(p, s, &s.frame, notes)?, &s.frame, frame)?;
    let b = crate::once::pulled_once(body, &tool, s.cut)?;
    // (nothing was done: the caller says so)
    if crate::combining::same_size(body, &b) {
        return Ok(b);
    }
    combined_well(body, &tool, if s.cut { 'c' } else { 'f' }, &b, quality)?;
    Ok(b)
}

/// the body as another plane sees it
fn moved(b: &Body, from: &Frame, to: &Frame) -> Result<Body, String> {
    let dir = |v: V3| [dot(v, to.u), dot(v, to.v), dot(v, to.n)];
    let o = dir([0, 1, 2].map(|i| from.o[i] - to.o[i]));
    b.placed(o, dir(from.u), dir(from.v), dir(from.n)).map_err(|_| String::from("refused: the kernel cannot turn this body"))
}

/// is a changed body whole: it closes, it can be measured, and its volume changed as it must
pub fn sound(was: &Body, now: &Body, want: Option<f64>) -> Result<(), String> {
    let bad = |what: &str| format!("refused: what the kernel made does not check ({what})");
    now.check().map_err(|_| bad("its faces do not close"))?;
    let v = now.volume_checked().map_err(|_| bad("its volume cannot be measured"))?;
    if v <= 0.0 {
        return Err(bad("nothing is left"));
    }
    if let (Some(d), Ok(before)) = (want, was.volume_checked()) {
        if (v - before - d).abs() > num!(relative.result_check.exchange_combined_well) * d.abs() + num!(relative.result_check.exchange_combined_near) * before.abs() {
            return Err(bad("its volume is not the one it must have"));
        }
    }
    Ok(())
}

/// the check of a body combined of two, one of them read: whole, drawable, and with the volumes of
/// the two (when the kernel also gives what they have in common, the sum must fit)
pub fn combined_well(a: &Body, tool: &Body, how: char, made: &Body, quality: [f64; 2]) -> Result<(), String> {
    sound(a, made, None)?;
    made.mesh_checked_rel(chord_of(made, quality), num!(mesh.heuristic.mesh_mesh_rel)).map_err(|e| format!("refused: the combined body cannot be drawn: {}", plain_refusal(e)))?;
    let (Ok(va), Ok(vt), Ok(v)) = (a.volume_checked(), tool.volume_checked(), made.volume_checked()) else { return Ok(()) };
    let both = if how == 'm' { Ok(v) } else { kernel::combine(a, tool, kernel::Combine::Common).ok().and_then(|b| b.volume_checked().ok()).ok_or(()) };
    let fits = match (how, both) {
        ('c', Ok(b)) => (va - b - v).abs() <= num!(relative.result_check.exchange_combined_well) * va,
        ('f', Ok(b)) => (va + vt - b - v).abs() <= num!(relative.result_check.exchange_combined_well) * (va + vt),
        ('c', _) => v < va,
        ('f', _) => v > va && v < (va + vt) * (1.0 + num!(relative.result_check.exchange_combined_near)),
        _ => v < va.min(vt) * (1.0 + num!(relative.result_check.exchange_combined_near)),
    };
    if fits { Ok(()) } else { Err(String::from("refused: what the kernel made of the two bodies does not check (its volume does not fit)")) }
}

/// `combined_well` where the kernel has proved already what it made (its own checks look at the new faces, their mesh and along lines through the
/// place of the cut): the body closes and its volume lies where the operation allows it. Not asked: what the two bodies have in
/// common, as a second boolean, and the mesh of the whole (setting boolean.proof whole)
pub fn combined_near(a: &Body, tool: &Body, how: char, made: &Body) -> Result<(), String> {
    sound(a, made, None)?;
    let (Ok(va), Ok(v)) = (a.volume_checked(), made.volume_checked()) else { return Ok(()) };
    let hair = num!(relative.result_check.exchange_combined_near) * va;
    let fits = match how {
        'c' => v < va + hair,
        'f' => v > va - hair && tool.volume_checked().map_or(true, |vt| v < (va + vt) * (1.0 + num!(relative.result_check.exchange_combined_near))),
        _ => v < va + hair && tool.volume_checked().map_or(true, |vt| v < vt * (1.0 + num!(relative.result_check.exchange_combined_near))),
    };
    if fits { Ok(()) } else { Err(String::from("refused: what the kernel made of the two bodies does not check (its volume does not fit)")) }
}

/// the hole of a fastener in a body where a file has part in: cut only where the way is clear,
/// and checked after
pub fn drilled(body: &mut Body, o: V3, dir: V3, d: &Drill, quality: [f64; 2]) -> Result<usize, String> {
    let (first, last) = (d.profile[0], d.profile[d.profile.len() - 1]);
    let wide = d.profile.iter().fold(0.0f64, |m, p| m.max(p[1]));
    if !hole_is_clear(body, o, dir, wide + d.chamfer, first[0] - num!(march.step.exchange_drilled), last[0] + num!(march.step.exchange_drilled), quality) {
        return Err(String::from("the hole of a fastener meets a round face or an edge of a part read from a STEP file: not supported yet"));
    }
    let mut b = body.clone();
    let plain = d.profile.len() == 2 && (first[1] - last[1]).abs() < num!(length.same_geometry.solids_screw_mesh) && d.chamfer <= 0.0;
    let n = if plain { crate::model::kernel_drill(&mut b, o, dir, first[1], first[0], last[0])? } else { crate::model::kernel_bore(&mut b, o, dir, &d.profile, d.chamfer)? };
    if n > 0 {
        sound(body, &b, None)?;
        if b.volume_checked().is_ok_and(|v| body.volume_checked().is_ok_and(|w| v >= w)) {
            return Err(String::from("the hole of a fastener: what the kernel made does not check"));
        }
        *body = b;
    }
    Ok(n)
}

/// an outline as a polygon that holds it
pub(crate) fn polygon(o: &Outline) -> Vec<[f64; 2]> {
    use crate::regions::Piece;
    let round = |c: [f64; 2], r: f64, from: f64, sweep: f64| {
        let n = ((sweep.abs() / std::f64::consts::TAU * 96.0).ceil() as usize).max(2);
        (0..n).map(move |i| from + sweep * i as f64 / n as f64).map(move |a| [c[0] + r * a.cos(), c[1] + r * a.sin()]).collect::<Vec<_>>()
    };
    match o {
        Outline::Path(p) => p.clone(),
        Outline::Circle(c, r) => round(*c, r / (std::f64::consts::PI / 96.0).cos(), 0.0, std::f64::consts::TAU),
        Outline::Bent(w) => w
            .iter()
            .flat_map(|p| match *p {
                Piece::Seg(a, _) => vec![a],
                Piece::Curve(s) => s.places(num!(mesh.chord.exchange_polygon)).into_iter().map(|t| s.at(t)).filter(|q| *q != s.end()).collect(),
                Piece::Arc { from, c, r, ccw, sweep, .. } => round(c, r, (from[1] - c[1]).atan2(from[0] - c[0]), if ccw { sweep } else { -sweep }),
            })
            .collect(),
    }
}

/// does a triangle of the body lie in the column over the outline between two heights (`local`
/// gives a point as the plane of the outline sees it)
pub fn in_the_way(m: &Mesh, local: &dyn Fn(V3) -> V3, outline: &[[f64; 2]], slab: [f64; 2]) -> bool {
    let pts: Vec<V3> = m.points.iter().map(|p| local(*p)).collect();
    m.triangles.iter().any(|t| {
        // the piece of the triangle between the two heights, seen from above
        let mut piece: Vec<V3> = t.iter().map(|i| pts[*i as usize]).collect();
        for (at, side) in [(slab[0], 1.0), (slab[1], -1.0)] {
            let far = |p: &V3| (p[2] - at) * side;
            let mut kept = vec![];
            for i in 0..piece.len() {
                let (a, b) = (piece[i], piece[(i + 1) % piece.len()]);
                let (da, db) = (far(&a), far(&b));
                if da >= 0.0 {
                    kept.push(a);
                }
                if (da < 0.0) != (db < 0.0) {
                    let k = da / (da - db);
                    kept.push([0, 1, 2].map(|j| a[j] + (b[j] - a[j]) * k));
                }
            }
            piece = kept;
        }
        !piece.is_empty() && overlap(&piece.iter().map(|p| [p[0], p[1]]).collect::<Vec<_>>(), outline)
    })
}

fn holds(poly: &[[f64; 2]], q: [f64; 2]) -> bool {
    (0..poly.len()).filter(|&i| {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0])
    }).count() % 2 == 1
}

fn overlap(a: &[[f64; 2]], b: &[[f64; 2]]) -> bool {
    let side = |p: [f64; 2], q: [f64; 2], r: [f64; 2]| (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0]);
    let cross = |p: [f64; 2], q: [f64; 2], r: [f64; 2], s: [f64; 2]| (side(p, q, r) > 0.0) != (side(p, q, s) > 0.0) && (side(r, s, p) > 0.0) != (side(r, s, q) > 0.0);
    a.iter().any(|p| holds(b, *p)) || holds(a, b[0]) || (0..a.len()).any(|i| (0..b.len()).any(|j| cross(a[i], a[(i + 1) % a.len()], b[j], b[(j + 1) % b.len()])))
}

/// may a round hole be cut here: every face its column meets is flat and holds the whole cut
/// (no edge of the body runs through the column)
pub fn hole_is_clear(b: &Body, o: V3, dir: V3, r: f64, from: f64, to: f64, quality: [f64; 2]) -> bool {
    let Ok(m) = b.mesh_checked_rel(chord_of(b, quality), num!(mesh.heuristic.mesh_mesh_rel)) else { return false };
    let seed = if dir[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let k = dot(seed, dir);
    let u = [0, 1, 2].map(|i| seed[i] - dir[i] * k);
    let l = dot(u, u).sqrt();
    let u = u.map(|x| x / l);
    let v = [dir[1] * u[2] - dir[2] * u[1], dir[2] * u[0] - dir[0] * u[2], dir[0] * u[1] - dir[1] * u[0]];
    let local = |p: V3| {
        let d = [0, 1, 2].map(|i| p[i] - o[i]);
        [dot(d, u), dot(d, v), dot(d, dir)]
    };
    let column = polygon(&Outline::Circle([0.0; 2], r));
    let mut rounds = Mesh { points: m.points.clone(), ..Mesh::default() };
    rounds.triangles = m.triangles.iter().zip(&m.face_of).filter(|(_, f)| !matches!(b.faces[**f as usize].surface, Surface::Plane { .. })).map(|t| *t.0).collect();
    // an edge as triangles without width
    rounds.triangles.extend(m.edges.iter().flat_map(|e| e.windows(2).map(|s| [s[0], s[1], s[1]])));
    !in_the_way(&rounds, &local, &column, [from, to])
}


// (the blank of a gear is not kept: its numbers give it again, Doc::give_blank)
inner_fields!(ReadPart { file, part, uncertainty, quality, ready ; gear });

#[cfg(test)]
mod tests;
