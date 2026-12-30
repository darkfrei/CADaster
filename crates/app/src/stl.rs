// STL: the bodies as triangles for 3D printing. Standard parts with a thread are written
// with their real thread when asked (the mesh of the kernel); every other body is the
// mesh of its B-rep at the chord given.

use crate::doc::{Doc, Print};
use crate::app::App;
use crate::project::{apply, Kind, Project};

pub struct Options {
    /// the largest distance between the triangles and the true surface, mm (stl.deviation_mm)
    pub chord: f64,
    /// the largest angle between neighbouring facets along a curve, degrees; 0: none (stl_ask.rs)
    pub angle: f64,
    /// threaded standard parts get their real thread
    pub threads: bool,
    /// a printed thread is made thinner (screws) or wider (nuts) by this much, mm
    pub clearance: f64,
    /// an assembly or the project is turned by this (to the up axis of the file); a part
    /// alone is written as it was built, lying on its own sketch plane
    pub turn: crate::project::Turn,
    /// rows that are not written with an assembly or the project (the tools)
    pub without: Vec<usize>,
    /// the wall of a vase as a regular net, made from its numbers (setting stl.vase_mesh)
    pub vase_net: bool,
    /// the edge wished in that net, mm; 0: from the size of the vase (stl.edge_mm)
    pub edge: f64,
    /// flat faces with well shaped triangles (stl.flat_faces)
    pub even_flats: bool,
    /// every body with regular nets on its faces (setting stl.mesh)
    pub regular: bool,
    /// how much longer a side may be than its neighbour in them (stl.grade)
    pub grade: f64,
    /// a part alone is written as it stands in the project (moved, turned, with `turn`), not in its own coordinates
    pub placed: bool,
}

/// points and triangles of one part in its own coordinates
pub(crate) type Soup = (Vec<[f64; 3]>, Vec<[u32; 3]>);

// the mesh of a threaded standard part with its real thread (the fastener meshes of the
// kernel); None: it has none. The metric flats (crest pitch/8, root pitch/4) are kept for
// every flank angle; a screw thread is made thinner and a nut thread wider by the clearance.
fn threaded(d: &Doc, o: &Options) -> Option<Result<Soup, String>> {
    use cadaster_kernel as kernel;
    let form = |major: f64, pitch: f64| kernel::ThreadForm { major, pitch, angle_deg: d.thread_angle, crest_flat: pitch / 8.0, root_flat: pitch / 4.0, left_hand: false };
    let made = match d.print? {
        Print::Screw { d: major, pitch, length, head, a, b, socket } => {
            let socket = (socket[0] > 0.0).then_some(socket);
            let head = match head {
                1 => kernel::Head::Hex { across: a, height: b, chamfer_deg: 30.0 },
                2 => kernel::Head::Countersunk { diameter: a, angle_deg: b, socket },
                3 => kernel::Head::Cylinder { diameter: a, height: b, socket },
                _ => kernel::Head::None,
            };
            // hexagon bolts (ISO 4017) are threaded up to the head; socket screws carry the
            // thread length b = 2 d + 12 when they are longer than that. The kernel ends
            // every thread in a run-out.
            let b = 2.0 * major + 12.0;
            let threaded = if matches!(head, kernel::Head::Hex { .. }) || length <= b + 3.0 * pitch { length } else { b };
            kernel::screw_mesh(&kernel::ScrewSpec { thread: form(major, pitch), length, threaded, tip_chamfer: pitch * 0.75, head, clearance: o.clearance }, o.chord)
        }
        Print::Nut { d: major, pitch, across, height } => kernel::nut_mesh(&kernel::NutSpec { thread: form(major, pitch), across, height, chamfer_deg: 30.0, clearance: o.clearance }, o.chord),
    };
    Some(made.map(|m| (m.points, m.triangles)).map_err(|e| format!("{}: the mesh with the real thread was refused: {e:?}", d.name)))
}

fn soup(d: &Doc, o: &Options) -> Result<(Soup, bool), String> {
    if let (true, Some(_)) = (o.threads && d.untouched(), d.print as Option<Print>) {
        if let Some(made) = threaded(d, o) {
            return made.map(|s| (s, true));
        }
    }
    let p = d.fine(o.chord)?.ok_or(format!("{} has no body", d.name))?;
    Ok(((p.points, p.triangles), false))
}

// the flat faces of these triangles filled evenly; the borders of the faces stay point by point
fn even(p: crate::model::Part) -> Soup {
    if p.solid.faces.len() != p.faces || p.face_of.len() != p.triangles.len() {
        return (p.points, p.triangles);
    }
    let to = |n: &[f64; 3]| [0, 1, 2].map(|i| p.base.u[i] * n[0] + p.base.v[i] * n[1] + p.base.n[i] * n[2]);
    let flat: Vec<Option<[f64; 3]>> = p.solid.faces.iter().map(|f| match &f.surface {
        cadaster_kernel::Surface::Plane { normal, .. } => Some(to(normal)),
        _ => None,
    }).collect();
    let mut m = cadaster_kernel::Mesh { points: p.points, triangles: p.triangles, face_of: p.face_of, edges: vec![] };
    cadaster_kernel::even_flats(&mut m, &flat);
    (m.points, m.triangles)
}

// as `soup`, with the even ways of 0.0.77 where the options ask for them; what is worth saying of a vase goes to `said`
fn soup_even(d: &Doc, o: &Options, said: &mut Vec<String>) -> Result<(Soup, bool), String> {
    let thread = o.threads && d.untouched() && d.print.is_some();
    if thread || !(o.even_flats || o.vase_net && d.vase.is_some()) {
        return soup(d, o);
    }
    let whole = || d.fine(o.chord)?.ok_or(format!("{} has no body", d.name));
    let part = match (d.vase.as_ref().filter(|k| k.counter.is_none()), o.vase_net) {
        (Some(k), true) => match crate::addons::vase::net(k, d, o.chord, o.edge, &whole)? {
            crate::addons::vase::Laid::Net(s, words) => {
                said.push(format!("{}: {words}", d.name));
                return Ok((s, false));
            }
            crate::addons::vase::Laid::Faces(p, why) => {
                said.push(format!("{}: written with the triangles of its faces, not as a regular net: {why}", d.name));
                *p
            }
        },
        _ => whole()?,
    };
    Ok((if o.even_flats { even(part) } else { (part.points, part.triangles) }, false))
}

// the body of a part with a regular net on every curved face (kernel regular_mesh.rs), and what there is to say of it
fn regular(d: &Doc, o: &Options) -> Result<(Soup, String), String> {
    let p = d.part.as_ref().ok_or(format!("{} has no body", d.name))?;
    let ask = cadaster_kernel::RegularAsk { chord: o.chord, edge: o.edge, grade: o.grade };
    let (m, made) = p.solid.mesh_regular(&ask).map_err(|_| String::from("a face could not be laid out"))?;
    let points = m.points.iter().map(|q| p.base.at(q[0], q[1], q[2])).collect();
    let short = |x: f64| { let t = format!("{x:.3}"); String::from(t.trim_end_matches('0').trim_end_matches('.')) };
    let mut words = format!("regular nets, sides at most about {} mm", short(made.edge));
    if made.chord < num!(mesh.heuristic.exchange_regular) * o.chord {
        words += &format!(", {} mm from the true surface instead of {} to keep the volume", short(made.chord), short(o.chord));
    }
    Ok(((points, m.triangles), words))
}

// a vase with cuts: its body with regular nets on the walls of the cuts and any triangles on its own faces, which the net of rings
// takes the place of
fn cuts_even(d: &Doc, o: &Options) -> Option<crate::model::Part> {
    let (read, p) = (d.read.as_ref()?, d.part.as_ref()?);
    if d.stands().1.is_some() {
        return None;
    }
    let rough: Vec<bool> = p.solid.faces.iter().map(|f| read.part.body.faces.iter().any(|g| g.surface == f.surface)).collect();
    let ask = cadaster_kernel::RegularAsk { chord: o.chord, edge: o.edge, grade: o.grade };
    let m = p.solid.mesh_regular_but(&ask, &rough).ok()?;
    let mut out = crate::screen::light(p);
    out.points = m.points.iter().map(|q| p.base.at(q[0], q[1], q[2])).collect();
    (out.triangles, out.face_of, out.edges) = (m.triangles, m.face_of, m.edges);
    out.normals = vec![];
    Some(out)
}

// as `soup_even`, with regular nets on every body (0.0.82) where the options ask for them
fn soup_regular(d: &Doc, o: &Options, said: &mut Vec<String>) -> Result<(Soup, bool), String> {
    if !o.regular || (d.vase.is_some() && !o.vase_net) {
        return soup_even(d, o, said);
    }
    if o.threads && d.untouched() && d.print.is_some() {
        // the mesh with the thread a little finer, then even triangles on it
        let fine = threaded(d, &Options { chord: num!(mesh.heuristic.exchange_soup_regular) * o.chord, without: vec![], ..*o });
        if let Some(Ok((points, triangles))) = fine {
            let ask = cadaster_kernel::RegularAsk { chord: o.chord, edge: o.edge, grade: o.grade };
            if let Ok(m) = cadaster_kernel::mesh_evened(&cadaster_kernel::Mesh { points, triangles, ..Default::default() }, &ask) {
                return Ok(((m.points, m.triangles), true));
            }
        }
        return soup(d, o);
    }
    let mut why_not = None;
    // (two united spirals have no one net of rings: the faces of the body get theirs)
    if let (Some(k), true) = (d.vase.as_ref().filter(|k| k.counter.is_none()), o.vase_net) {
        let whole = || match cuts_even(d, o) {
            Some(p) => Ok(p),
            None => d.fine(o.chord)?.ok_or(format!("{} has no body", d.name)),
        };
        match crate::addons::vase::net(k, d, o.chord, o.edge, &whole)? {
            crate::addons::vase::Laid::Net((points, triangles), words) => {
                said.push(format!("{}: {words}", d.name));
                let m = cadaster_kernel::mesh_tidied(cadaster_kernel::Mesh { points, triangles, ..Default::default() }, num!(mesh.heuristic.exchange_soup_regular_2) * o.chord);
                return Ok(((m.points, m.triangles), false));
            }
            crate::addons::vase::Laid::Faces(_, why) => why_not = Some(why),
        }
    }
    match regular(d, o) {
        Ok((s, words)) => {
            said.push(match why_not {
                Some(why) => format!("{}: {words}; not as one net of rings: {why}", d.name),
                None => format!("{}: {words}", d.name),
            });
            Ok((s, false))
        }
        Err(why) => {
            said.push(format!("{}: written with the triangles of its faces, not as regular nets: {why}", d.name));
            // (a vase was looked at above)
            soup_even(d, &Options { vase_net: false, without: vec![], ..*o }, said)
        }
    }
}

// as `soup_regular`, with the distance and the edge that stl.deviation_mm and stl.angle_deg give this part (stl_ask.rs)
fn soup_asked(d: &Doc, o: &Options, said: &mut Vec<String>) -> Result<(Soup, bool), String> {
    soup_regular(d, &crate::stl_ask::asked(d, o), said)
}

/// the triangles of one part in its own coordinates, as a file gets them
pub(crate) fn own_net(d: &Doc, o: &Options) -> Result<Soup, String> {
    soup_asked(d, o, &mut vec![]).map(|x| x.0)
}

/// what was said of the vases, for the answer: the first few
pub fn few(said: &[String]) -> String {
    let more = if said.len() > 4 { format!("; and {} more", said.len() - 4) } else { String::new() };
    said.iter().take(4).map(|s| format!("; {s}")).collect::<String>() + &more
}

/// `write_said` without the words
#[cfg(test)]
pub fn write(project: &Project, node: Option<usize>, o: &Options) -> Result<(Vec<u8>, usize, usize), String> {
    write_said(project, node, o).map(|(bytes, n, real, _)| (bytes, n, real))
}

/// a binary STL of one row (a part in its own coordinates; an assembly with everything in
/// it at its place) or, with None, of the whole project. Answers the bytes, the number of
/// triangles, how many parts carry a real thread, and what there is to say of the vases.
#[allow(clippy::type_complexity)]
pub fn write_said(project: &Project, node: Option<usize>, o: &Options) -> Result<(Vec<u8>, usize, usize, Vec<String>), String> {
    let mut said = vec![];
    let mut tris: Vec<[[f64; 3]; 3]> = vec![];
    let mut real = 0;
    let alone = node.filter(|n| matches!(project.nodes[*n].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)));
    let rows: Vec<usize> = match (alone, node) {
        (Some(n), _) => vec![n],
        (None, Some(n)) => project.written_in(n, &o.without),
        (None, None) => (0..project.nodes.len()).filter(|i| matches!(project.nodes[*i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && project.visible(*i) && !o.without.contains(i)).collect(),
    };
    // (a body that stands at several places is laid out once)
    let mut known: std::collections::HashMap<usize, (Soup, bool)> = Default::default();
    for i in rows {
        let Kind::Part(d) = &project.nodes[project.owner(i)].kind else { continue };
        if d.part.is_none() {
            continue;
        }
        let ((points, triangles), threaded) = match known.entry(project.owner(i)) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => e.insert(soup_asked(d, o, &mut said)?),
        };
        real += *threaded as usize;
        let own = alone.is_some() && !o.placed;
        let (t, s) = if own { (crate::project::ID, [0.0; 3]) } else { project.pose_of(i) };
        let put = |q: [f64; 3]| {
            let r = apply(&t, q);
            let r = [r[0] + s[0], r[1] + s[1], r[2] + s[2]];
            if own { r } else { apply(&o.turn, r) }
        };
        tris.extend(triangles.iter().map(|tr| tr.map(|k| put(points[k as usize]))));
    }
    if tris.is_empty() {
        return Err(String::from("there is no body to write"));
    }
    let mut out = vec![0u8; 80];
    out[..14].copy_from_slice(b"CADaster STL  ");
    out.extend((tris.len() as u32).to_le_bytes());
    for t in &tris {
        let (a, b) = ([0, 1, 2].map(|k| t[1][k] - t[0][k]), [0, 1, 2].map(|k| t[2][k] - t[0][k]));
        let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(num!(guard.division.mesh));
        for x in n {
            out.extend(((x / l) as f32).to_le_bytes());
        }
        for p in t {
            for x in p {
                out.extend((*x as f32).to_le_bytes());
            }
        }
        out.extend([0u8, 0]);
    }
    said.dedup();
    Ok((out, tris.len(), real, said))
}

impl App {
    /// a part alone is written as it stands in the project (setting stl.pose)
    pub(crate) fn stl_placed(&self) -> bool {
        self.set.s("stl.pose").trim() == "project"
    }

    /// writes an STL: the row alone, or with None the whole project; next to the program or to the path given. `placed`: a part
    /// alone as it stands in the project (true) or in its own coordinates, upright as it was built (false); None: what
    /// stl.pose says. The answer names which it was
    pub(crate) fn save_stl_posed(&mut self, node: Option<usize>, path: Option<&str>, anyway: bool, placed: Option<bool>) -> bool {
        let Some(warning) = self.may_export(node, anyway) else { return false };
        let dir = self.folder();
        if path.is_none() {
            let _ = std::fs::create_dir_all(crate::places::exports(&dir));
        }
        let name = node.map_or(String::from("Project"), |n| self.project.nodes[n].name.clone());
        let file = crate::app::plain_file_name(&name);
        let to = path.map_or(crate::places::export_file(&dir, &format!("{file}.stl")), std::path::PathBuf::from);
        let options = Options { placed: placed.unwrap_or(self.stl_placed()), ..self.stl_options() };
        let made = write_said(&self.project, node, &options).and_then(|(bytes, n, real, said)| crate::show::write(&to, &bytes).map(|_| (n, real, said, crate::stl_ask::size_said(bytes.len() as u64, &self.set))).map_err(|e| e.to_string()));
        let alone = node.is_some_and(|n| matches!(self.project.nodes[n].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)));
        let pose = match (alone, options.placed) {
            (true, true) => "; as it stands in the project (stl.pose project)",
            // (said always: a part that was turned for printing is not turned in this file)
            (true, false) => "; in its own coordinates, not as it was moved or turned (stl.pose own; the word pose project writes it as it stands)",
            _ => "",
        };
        self.note = match &made {
            Ok((n, real, said, (size, large))) => format!("saved {} ({size}): {n} triangles{}{}{pose}{large}", to.display(), if *real > 0 { format!(", {real} with a real thread") } else { String::new() }, few(said)),
            Err(e) => format!("! not saved: {e}"),
        };
        if made.is_ok() {
            crate::show::said_saved(self, &to, "");
            self.note += &warning;
            self.say_thread(node, true);
        }
        // (no path was given: a button)
        if path.is_none() {
            self.say_short(&to);
        }
        made.is_ok()
    }

    /// `stl`, `stlall`, `step`, `stepall` as a typed line or a made button: the same files a script writes. What was written, or
    /// why not
    pub(crate) fn export_line(&mut self, cmd: &str) -> Result<String, String> {
        let word = cmd.split_whitespace().next().unwrap_or("");
        let anyway = crate::pairs::has_word(cmd, "anyway");
        if matches!(word, "stlall" | "stepall") {
            let file = crate::pairs::file_of(cmd)?;
            match word {
                "stlall" => {
                    self.save_stl_posed(None, Some(&file), anyway, None);
                }
                _ => self.save_step_any(None, std::path::Path::new(&file), anyway),
            }
            return Ok(self.note.clone());
        }
        let (file, row) = crate::pairs::file_and_row(cmd, &self.selected_labels())?;
        let node = self.project.find(&row)?;
        match word {
            "stl" => {
                let placed = crate::pairs::pose_of(cmd)?;
                self.save_stl_posed(Some(node), Some(&file), anyway, placed);
            }
            _ => self.save_step_any(Some(node), std::path::Path::new(&file), anyway),
        }
        Ok(self.note.clone())
    }

    /// one STEP file where the person wants it: a part alone, an assembly or the whole project; `anyway`: also a part that is
    /// not cut as it should be
    pub(crate) fn save_step_any(&mut self, node: Option<usize>, path: &std::path::Path, anyway: bool) {
        let node = node.map(|n| self.project.leader(n));
        let Some(warning) = self.may_export(node, anyway) else { return };
        let text = match node {
            Some(n) => crate::stepasm::of_row(self, n),
            None => crate::stepasm::write(&self.project, &self.lib, &self.set, None, "Project", &self.export_turn()),
        };
        let there = crate::export_said::there(&path.to_string_lossy());
        self.note = match text.and_then(|t| crate::show::write(path, t).map_err(|e| e.to_string())) {
            Ok(()) => format!("saved {}{there}{warning}", path.display()),
            Err(e) => format!("! not saved: {e}"),
        };
        if !self.note.starts_with('!') {
            match node {
                Some(n) => crate::recent::used_one(self, path, n),
                None => crate::recent::used(self, path, 0),
            }
        }
        crate::show::said_saved(self, path, &warning);
        self.say_thread(node, false);
    }

    /// the button "STL of everything": every shown part at its place, in one file
    pub(crate) fn stl_everything(&mut self) {
        if !self.wants_file(crate::filedialog::What::SaveStl(None)) {
            self.save_stl_posed(None, None, false, None);
        }
    }
}
