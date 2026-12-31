// A CLOSED MESH BECOMES A PART: `mesh.recognise row "Boat.1"` (or `file "boat.stl"`): every flat region of the mesh is one flat face
// (kernel recognise.rs). The part is an ordinary one: faces to select, cuts, fillets, STEP. The mesh row stays as the reference and is hidden.
//
//   Ask                        the words, read
//   KINDS                      what can be looked for (setting recognise.kinds). A new kind of the kernel is one line here
//   Project::recognise_form    `mesh.recognise` as the log keeps it: THE BODY THAT WAS FOUND IS WRITTEN INTO THE LINE, behind `as`, with what it
//                              came from (mesh, kinds, angle, within). So the line runs again without the STL file, on any computer, and
//                              a later version that recognises better does not change a project that is there
//   Project::recognise_run     runs such a line
//   Project::mesh_faults       `mesh.holes`: what keeps a mesh from becoming a part, place by place; a question, nothing changes
use super::*;
use crate::pairs::{self, Norm};
use crate::stepin::ReadPart;
use cadaster_kernel::{self as kernel, recognise_stages::shortest_numbers, Net, NetAsk, NetFaults, NetKind, NetShell, NetStop};
use std::path::Path;

const EXAMPLE: &str = "mesh.recognise row \"Boat.1\"   or   mesh.recognise file \"C:\\meshes\\boat.stl\" scale 25.4   or   mesh.recognise row \"Boat.1\" kinds flat angle 0.1 within 0.001 shell 2|all name Hull   (a closed mesh becomes a part; kinds flat: every flat region is one face; angle: triangles whose directions differ by no more than this, in degrees, and within: whose corners lie no farther than this from one plane, in mm, are one face; shell: which of several separate bodies, the largest is 1)";

/// the words of `kinds`, and what they are for the kernel
const KINDS: &[(&str, NetKind)] = &[("flat", NetKind::Flat)];

/// the names of the kinds, for the settings
pub(crate) const KIND_NAMES: &[&str] = &["flat"];

fn wrong(why: &str) -> String {
    format!("mesh.recognise: {why}. It is: {EXAMPLE}")
}
fn cannot(why: &str) -> String {
    format!("mesh.recognise: {why}")
}

pub(crate) fn is_recognise(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("mesh.recognise")
}

/// such a line in the pair form: it goes through as it is, `Project::recognise_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

/// what the settings say when a line does not (recognise.*)
#[derive(Clone, Debug, PartialEq)]
pub struct Recognising {
    pub kinds: String,
    pub angle_deg: f64,
    pub within: f64,
    /// several separate bodies in one mesh: all of them, each a part; else the line is refused and asks which
    pub all: bool,
}

impl Default for Recognising {
    fn default() -> Recognising {
        Recognising { kinds: String::from("flat"), angle_deg: 0.1, within: 0.001, all: false }
    }
}

#[derive(Default)]
struct Ask {
    row: Option<String>,
    file: Option<String>,
    scale: Option<f64>,
    kinds: Vec<&'static str>,
    angle: Option<f64>,
    within: Option<f64>,
    shell: Option<NetShell>,
    name: Option<String>,
    exact: bool,
    /// where it stands: the turn row by row, then the shift
    pose: Option<Pose>,
    /// the bodies when they were found already
    made: Vec<String>,
}

/// the kinds of a text ("flat"), each once, in the order of the table
pub(crate) fn kinds_of(words: &[&str]) -> Result<Vec<&'static str>, String> {
    if let Some(x) = words.iter().find(|w| !KINDS.iter().any(|k| k.0 == **w)) {
        return Err(format!("kinds: {}, not {x}", KIND_NAMES.join(", ")));
    }
    Ok(KINDS.iter().map(|k| k.0).filter(|k| words.contains(k)).collect())
}

fn ask(cmd: &str) -> Result<Ask, String> {
    const WORDS: &[&str] = &["row", "file", "scale", "kinds", "angle", "within", "shell", "name", pairs::EXACT, "pose", "as"];
    let w = pairs::tokens(cmd);
    let (mut a, mut i) = (Ask::default(), 1);
    while let Some(word) = w.get(i).map(String::as_str) {
        let to = (i + 1..w.len()).find(|k| WORDS.contains(&w[*k].as_str())).unwrap_or(w.len());
        let given: Vec<&str> = w[i + 1..to].iter().map(|x| x.trim_matches('"')).collect();
        let number = |least: f64, what: &str| match given[..] {
            [x] => x.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite() && *v > least).ok_or_else(|| wrong(&format!("{word} needs {what}"))),
            _ => Err(wrong(&format!("{word} needs {what}"))),
        };
        let text = |what: &str| if given.is_empty() { Err(wrong(&format!("{word} needs {what}"))) } else { Ok(given.join(" ")) };
        match word {
            "row" => a.row = Some(text("the name of a mesh")?),
            "file" => a.file = Some(text("the path of an STL file")?),
            "scale" => a.scale = Some(number(0.0, "a number above 0")?),
            "angle" => a.angle = Some(number(0.0, "an angle in degrees above 0")?).filter(|v| *v < 45.0),
            "within" => a.within = Some(number(0.0, "a size in mm above 0")?),
            "kinds" => {
                a.kinds = kinds_of(&given).map_err(|e| wrong(&e))?;
                if a.kinds.is_empty() {
                    return Err(wrong(&format!("kinds needs one of {}", KIND_NAMES.join(", "))));
                }
            }
            "shell" => a.shell = Some(match given[..] {
                ["all"] => NetShell::All,
                [n] => NetShell::One(n.parse().ok().filter(|n| *n > 0).ok_or_else(|| wrong("shell is the number of a body, from 1, or all"))?),
                _ => return Err(wrong("shell is the number of a body, from 1, or all")),
            }),
            "name" => a.name = Some(text("a name")?),
            pairs::EXACT if given.is_empty() => a.exact = true,
            "pose" => {
                let v: Vec<f64> = given.iter().filter_map(|x| x.parse().ok()).filter(|x: &f64| x.is_finite()).collect();
                let [a1, a2, a3, b1, b2, b3, c1, c2, c3, x, y, z] = v[..] else { return Err(wrong("pose has 12 numbers: three rows of a turn, and the shift")) };
                a.pose = Some(([[a1, a2, a3], [b1, b2, b3], [c1, c2, c3]], [x, y, z]));
            }
            "as" => {
                a.made = given.iter().map(|s| s.to_string()).collect();
                if a.made.is_empty() || to != w.len() {
                    return Err(wrong("behind as stand the bodies that were found, the last thing of the line"));
                }
            }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        }
        if word == "angle" && a.angle.is_none() {
            return Err(wrong("angle is below 45 degrees"));
        }
        i = to;
    }
    if a.row.is_some() && a.file.is_some() {
        return Err(wrong("row or file, not both"));
    }
    if a.scale.is_some() && a.file.is_none() {
        return Err(wrong("scale belongs to file: a mesh that is shown has its own"));
    }
    Ok(a)
}

// ---------------------------------------------------------------- bytes in a line

const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// bytes as letters, digits, - and _ (base64url without padding), and their check sum in front: a line that was cut off or changed is seen
fn to_letters(b: &[u8]) -> String {
    let sum = (crate::stepin::checksum(b) as u32).to_le_bytes();
    let all: Vec<u8> = sum.iter().chain(b).copied().collect();
    let mut out = String::with_capacity(all.len() * 4 / 3 + 4);
    for c in all.chunks(3) {
        let n = c.iter().fold(0u32, |n, x| n << 8 | u32::from(*x)) << (8 * (3 - c.len()));
        (0..=c.len()).for_each(|k| out.push(LETTERS[(n >> (18 - 6 * k)) as usize & 63] as char));
    }
    out
}

fn from_letters(s: &str) -> Option<Vec<u8>> {
    let mut back = [255u8; 256];
    LETTERS.iter().enumerate().for_each(|(k, c)| back[*c as usize] = k as u8);
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    for c in s.as_bytes().chunks(4) {
        let v: Vec<u32> = c.iter().map(|x| u32::from(back[*x as usize])).collect();
        if c.len() < 2 || v.iter().any(|x| *x > 63) {
            return None;
        }
        let n = v.iter().fold(0u32, |n, x| n << 6 | x) << (6 * (4 - c.len()));
        (0..c.len() - 1).for_each(|k| out.push((n >> (16 - 8 * k)) as u8));
    }
    let sum = u32::from_le_bytes(out.get(..4)?.try_into().ok()?);
    let data = out.split_off(4);
    (crate::stepin::checksum(&data) as u32 == sum).then_some(data)
}

// ---------------------------------------------------------------- words

fn spot(p: &[f64; 3]) -> String {
    p.map(crate::doc::short).join(" ")
}

/// what a refusal of the kernel means for the person
fn refusal(name: &str, stop: &NetStop) -> String {
    let more = match stop {
        NetStop::Faults(f) if !f.holes.is_empty() => " The mesh must be closed first. mesh.holes lists every hole and every other fault",
        NetStop::Faults(_) => " The mesh must be a closed surface first, every side between exactly two triangles. mesh.holes lists every place",
        NetStop::Crossings(_) => " The mesh must be free of that first. mesh.holes lists every place",
        NetStop::Shells(_) => " Say which one: shell 1 is the largest; shell all makes a part of each (setting recognise.several all: always)",
        _ => "",
    };
    cannot(&format!("{name} is refused: {stop}.{more}")).trim_end().to_string()
}

/// the faults of a mesh as lines: one for every place
fn fault_lines(name: &str, f: &NetFaults, crossings: &[[f64; 3]]) -> String {
    let mut out = vec![];
    let count = |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    if f.none() && crossings.is_empty() {
        return format!("{name}: closed, no holes, no crossings");
    }
    out.push(format!("{name}: {}, {}, {}, {}, {}", count(f.holes.len(), "hole", "holes"), count(f.crowded.len(), "side with more than two triangles", "sides with more than two triangles"), count(f.turned.len(), "side between triangles that run opposite ways", "sides between triangles that run opposite ways"), count(f.empty.len(), "triangle without area", "triangles without area"), count(crossings.len(), "crossing", "crossings")));
    for (k, h) in f.holes.iter().enumerate() {
        out.push(format!("hole {}: {} sides, size {}, at {}{}", k + 1, h.sides, spot(&h.size), spot(&h.at), if h.closed { "" } else { ", its border does not close" }));
    }
    f.crowded.iter().enumerate().for_each(|(k, c)| out.push(format!("crowded {}: {} triangles, at {}", k + 1, c.1, spot(&c.0))));
    f.turned.iter().enumerate().for_each(|(k, c)| out.push(format!("turned {}: at {}", k + 1, spot(c))));
    f.empty.iter().enumerate().for_each(|(k, c)| out.push(format!("no area {}: at {}", k + 1, spot(c))));
    crossings.iter().enumerate().for_each(|(k, c)| out.push(format!("crossing {}: at {}", k + 1, spot(c))));
    out.join("\n")
}

/// the numbers of the file as short as they can be written, then the factor
fn sized(net: &Net, scale: f64) -> Net {
    let n = shortest_numbers(net);
    if scale == 1.0 { n } else { Net { points: n.points.iter().map(|p| p.map(|v| v * scale)).collect(), ..n } }
}

impl Project {
    /// the mesh a line means: the row it names, the selected one, the only one that is shown
    fn recognise_row(&self, name: Option<&str>, word: &str) -> Result<usize, String> {
        let is = |i: &usize| matches!(self.nodes[*i].kind, Kind::Mesh(_));
        if let Some(n) = name {
            let i = self.find(n).map_err(|e| format!("{word}: {e}"))?;
            return if is(&i) { Ok(i) } else { Err(format!("{word}: {} is no mesh", self.nodes[i].name)) };
        }
        let chosen: Vec<usize> = self.selection.iter().filter_map(|l| self.nodes.iter().position(|n| n.name == *l)).filter(is).collect();
        let shown: Vec<usize> = (0..self.nodes.len()).filter(is).filter(|i| self.visible(*i)).collect();
        match (&chosen[..], &shown[..]) {
            ([i], _) | ([], [i]) => Ok(*i),
            ([], []) => Err(format!("{word}: no mesh is shown: stl.open file \"boat.stl\" shows one, or name a file: {word} file \"boat.stl\"")),
            _ => Err(format!("{word}: several meshes are there: say which (row)")),
        }
    }

    /// the triangles a line means in mm, what they are called, and where they stand
    pub(crate) fn recognise_net(&self, row: Option<&str>, file: Option<&str>, scale: Option<f64>, word: &str) -> Result<(Net, String, Pose, Option<usize>), String> {
        if let Some(f) = file {
            let net = underlay::file_net(f, self).map_err(|e| format!("{word}: {e}"))?;
            return Ok((sized(&net, scale.unwrap_or(1.0)), underlay::file_name(f).to_string(), (ID, [0.0; 3]), None));
        }
        let i = self.recognise_row(row, word)?;
        let name = self.nodes[i].name.clone();
        let (net, scale) = self.mesh_row(i).ok_or(String::new()).and_then(|u| u.net()).map_err(|why| format!("{word}: {name} has no triangles: {why}"))?;
        Ok((sized(net, scale), name, self.pose_of(i), Some(i)))
    }

    /// `mesh.recognise` as the log keeps it: the bodies are found here and written into the line; and what was filled in, what came out
    pub(super) fn recognise_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        if !a.made.is_empty() {
            return Ok((cmd.trim().to_string(), vec![]));
        }
        let set = &self.recognising;
        let mut said = vec![];
        let kinds = if a.kinds.is_empty() {
            said.push(format!("kinds {}", set.kinds));
            kinds_of(&set.kinds.split_whitespace().collect::<Vec<_>>()).map_err(|e| cannot(&e))?
        } else {
            a.kinds.clone()
        };
        let angle = a.angle.unwrap_or_else(|| { said.push(format!("angle {}", set.angle_deg)); set.angle_deg });
        let within = a.within.unwrap_or_else(|| { said.push(format!("within {}", set.within)); set.within });
        let shell = a.shell.unwrap_or(if set.all { NetShell::All } else { NetShell::Only });
        let (net, name, pose, row) = self.recognise_net(a.row.as_deref(), a.file.as_deref(), a.scale, "mesh.recognise")?;
        let want = NetAsk { kinds: KINDS.iter().filter(|k| kinds.contains(&k.0)).map(|k| k.1).collect(), angle_deg: angle, within, shell };
        let r = kernel::recognise_net(&net, &want).map_err(|e| refusal(&name, &e))?;
        // what is worth knowing of the way there
        let most = |f: &dyn Fn(&kernel::NetBody) -> f64| r.bodies.iter().map(f).fold(0.0, f64::max);
        said.push(format!("{} triangles, no corner farther than {} mm from its face", r.bodies.iter().map(|b| b.triangles).sum::<usize>(), underlay::cut((most(&|b| b.off) * 1e6).ceil() / 1e6)));
        let gap = most(&|b| b.gap);
        if gap > num!(iterate.residual.model) {
            said.push(format!("! more flat faces meet in some corners than fit together with the digits of the mesh: corners lie up to {} mm off their faces", underlay::cut((gap * 1e6).ceil() / 1e6)));
        }
        if r.welded > 0 {
            said.push(format!("{} corners drawn together", r.welded));
        }
        if r.caps > 0 {
            said.push(format!("{} triangles without a height taken up by their neighbours", r.caps));
        }
        if r.turned {
            said.push(String::from("the mesh was inside out and was turned"));
        }
        let mut out = String::from("mesh.recognise");
        match (row, &a.file) {
            (Some(_), _) => out += &format!(" row \"{name}\""),
            // (the file is not needed again: its name says where the body is from, its folder is nobody's business)
            _ => out += &format!(" file \"{name}\"{}", a.scale.filter(|s| *s != 1.0).map_or(String::new(), |s| format!(" scale {s}"))),
        }
        out += &format!(" kinds {} angle {angle} within {within}", kinds.join(" "));
        match shell {
            NetShell::Only => {}
            NetShell::One(n) => out += &format!(" shell {n}"),
            NetShell::All => out += " shell all",
        }
        if let Some(n) = &a.name {
            out += &format!(" name \"{n}\"{}", if a.exact { " exact_name" } else { "" });
        }
        if pose != (ID, [0.0; 3]) {
            out += &format!(" pose {}", pose.0.iter().flatten().chain(&pose.1).map(|v| format!("{}", v + 0.0)).collect::<Vec<_>>().join(" "));
        }
        out += " as";
        for b in &r.bodies {
            out.push(' ');
            out += &to_letters(&kernel::flat_bytes(&b.body).ok_or_else(|| cannot("the body cannot be written down"))?);
        }
        Ok((out, said))
    }

    /// runs a line that `recognise_form` wrote (one written by hand is written out first)
    pub(super) fn recognise_run(&mut self, cmd: &str) -> Result<String, String> {
        let written;
        let cmd = if ask(cmd)?.made.is_empty() {
            written = self.recognise_form(cmd)?.0;
            &written
        } else {
            cmd
        };
        let a = ask(cmd)?;
        let from = a.row.clone().or(a.file.clone()).unwrap_or_default();
        let world = a.pose.unwrap_or((ID, [0.0; 3]));
        let mut bodies = vec![];
        for m in &a.made {
            let bytes = from_letters(m).ok_or_else(|| cannot("the body in the line is damaged"))?;
            bodies.push(kernel::flat_from_bytes(&bytes).map_err(|e| cannot(&e))?);
        }
        let stem = match &a.row {
            Some(r) => parted(r).0,
            None => crate::stepin::ascii(from.rsplit_once('.').map_or(from.as_str(), |s| s.0)),
        };
        let stem = if stem.trim().is_empty() { String::from("Part") } else { stem };
        let several = bodies.len() > 1;
        // all are made before the first gets a row
        let mut docs = vec![];
        for (body, volume) in bodies {
            let gap = body.faces.iter().filter(|f| f.outer.len() > 3 || !f.inner.is_empty()).map(|f| kernel_gap(&body, f)).fold(0.0, f64::max);
            let faces = body.faces.len();
            let read = ReadPart::made(&format!("recognised {from}, {faces} flat faces"), body, volume, (2.0 * gap).max(num!(iterate.residual.model)), self.quality);
            let mut doc = Doc::from_file("", read, self.quality).map_err(|e| cannot(&e))?;
            doc.default_height = self.height;
            docs.push((doc, volume, faces));
        }
        let mut said = vec![];
        let count = docs.len();
        for (mut doc, volume, faces) in docs {
            doc.name = match &a.name {
                Some(n) if !several => self.given(n, a.exact, None),
                Some(n) => self.numbered(n, &[]),
                None => self.numbered(&stem, &[]),
            };
            let name = self.seat(None, doc, world);
            if said.len() < 5 {
                said.push(format!("new part {name}: {faces} flat faces, {volume:.3} mm3"));
            }
        }
        if count > said.len() {
            said.push(format!("and {} more", count - said.len()));
        }
        self.open = NONE;
        // the two would lie in one place
        let mesh = a.row.as_deref().and_then(|r| self.nodes.iter().position(|n| n.name == r)).filter(|i| matches!(self.nodes[*i].kind, Kind::Mesh(_)));
        if let Some(i) = mesh.filter(|i| self.nodes[*i].shown) {
            self.nodes[i].shown = false;
            said.push(format!("the mesh {from} is hidden (show row \"{from}\")"));
        }
        Ok(format!("recognised {from}: {}", said.join("; ")))
    }

    /// `mesh.holes [row <mesh> | file <path>]`: a question
    pub(crate) fn mesh_faults(&self, cmd: &str) -> Result<String, String> {
        let a = ask(cmd).map_err(|_| String::from("mesh.holes: it is mesh.holes, mesh.holes row \"Boat.1\" or mesh.holes file \"C:\\meshes\\boat.stl\" (what keeps a mesh from becoming a part: its holes, sides of more than two triangles, crossings, each with its place)"))?;
        let (net, name, (t, s), _) = self.recognise_net(a.row.as_deref(), a.file.as_deref(), a.scale, "mesh.holes")?;
        let (mut f, mut x) = kernel::net_trouble(&net);
        // (where the mesh stands now)
        if (t, s) != (ID, [0.0; 3]) {
            let put = |p: &mut [f64; 3]| { let q = apply(&t, *p); *p = [0, 1, 2].map(|k| q[k] + s[k]) };
            f.holes.iter_mut().for_each(|h| put(&mut h.at));
            f.crowded.iter_mut().for_each(|h| put(&mut h.0));
            f.turned.iter_mut().chain(&mut f.empty).chain(&mut x).for_each(put);
        }
        Ok(fault_lines(&name, &f, &x))
    }
}

/// how far a corner of a flat face lies off its plane
fn kernel_gap(b: &kernel::Body, f: &kernel::Face) -> f64 {
    let kernel::Surface::Plane { origin, normal } = &f.surface else { return 0.0 };
    f.inner.iter().chain(Some(&f.outer)).flatten().map(|(e, back)| {
        let p = b.vertices[b.edge_ends(*e, *back).0 .0 as usize];
        (0..3).map(|k| (p[k] - origin[k]) * normal[k]).sum::<f64>().abs()
    }).fold(0.0, f64::max)
}

// ---------------------------------------------------------------- in the window

use crate::app::App;

/// the line of the menu of a mesh
pub(crate) const MENU: &str = "Make a part of it (flat faces)";

impl App {
    /// the settings recognise.*
    pub(crate) fn recognising(&self) -> Recognising {
        let d = Recognising::default();
        let above = |k: &str, d: f64| Some(self.set.n(k)).filter(|v| *v > 0.0).unwrap_or(d);
        Recognising { kinds: self.set.s("recognise.kinds").to_string(), angle_deg: above("recognise.angle_deg", d.angle_deg), within: above("recognise.within_mm", d.within), all: self.set.s("recognise.several") == "all" }
    }

    /// the rows that are meshes, as parts, one after the other
    pub(crate) fn mesh_recognise(&mut self, rows: &[usize]) {
        let names: Vec<String> = rows.iter().filter(|r| self.project.mesh_row(**r).is_some()).map(|r| self.project.nodes[*r].name.clone()).collect();
        for n in names {
            if !self.run(&format!("mesh.recognise row \"{n}\"")) {
                break;
            }
        }
    }

    /// `mesh.holes`: a question, not a step of the project
    pub(crate) fn mesh_holes(&mut self, cmd: &str) -> bool {
        self.project.selection = self.selected_labels();
        let r = self.project.mesh_faults(cmd);
        let ok = r.is_ok();
        self.note = r.unwrap_or_else(|e| format!("! {e}"));
        ok
    }

    /// a file goes straight into a part, without a row for the mesh
    pub(crate) fn mesh_part_path(&mut self, path: &Path) {
        self.run(&format!("mesh.recognise file \"{}\"", path.display()));
    }

    pub(crate) fn mesh_part_list(&mut self) {
        let items: Vec<String> = self.files_in("import-stl", &[".stl", ".STL"]).iter().map(|f| crate::stepin::ascii(f)).collect();
        match items.is_empty() {
            true => self.note = String::from("! no STL files in the folder import-stl beside the program: put them there, or show the mesh first (drag the file onto the window) and make a part of its row"),
            false => self.popup_open("stl_part", items),
        }
    }

    pub(crate) fn mesh_part_chosen(&mut self, item: &str) {
        match self.files_in("import-stl", &[".stl", ".STL"]).into_iter().find(|f| crate::stepin::ascii(f) == item) {
            Some(f) => self.mesh_part_path(&crate::places::stl_files(&self.folder()).join(f)),
            None => self.note = format!("! {item} is not in the folder import-stl any more"),
        }
    }
}

#[cfg(test)]
#[path = "recognising_tests.rs"]
mod tests;
