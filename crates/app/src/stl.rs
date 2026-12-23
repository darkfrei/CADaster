// STL: the bodies as triangles for 3D printing. Standard parts with a thread are written
// with their real thread when asked (the mesh of the kernel); every other body is the
// mesh of its B-rep at the chord given.

use crate::doc::{Doc, Print};
use crate::project::{apply, Kind, Project};

pub struct Options {
    /// the largest distance between the triangles and the true surface, mm
    pub chord: f64,
    /// threaded standard parts get their real thread
    pub threads: bool,
    /// a printed thread is made thinner (screws) or wider (nuts) by this much, mm
    pub clearance: f64,
    /// an assembly or the project is turned by this (to the up axis of the file); a part
    /// alone is written as it was built, lying on its own sketch plane
    pub turn: crate::project::Turn,
    /// rows that are not written with an assembly or the project (the tools)
    pub without: Vec<usize>,
}

/// points and triangles of one part in its own coordinates
type Soup = (Vec<[f64; 3]>, Vec<[u32; 3]>);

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

/// a binary STL of one row (a part in its own coordinates; an assembly with everything in
/// it at its place) or, with None, of the whole project. Answers the bytes, the number of
/// triangles and how many parts carry a real thread.
pub fn write(project: &Project, node: Option<usize>, o: &Options) -> Result<(Vec<u8>, usize, usize), String> {
    let mut tris: Vec<[[f64; 3]; 3]> = vec![];
    let mut real = 0;
    let alone = node.filter(|n| matches!(project.nodes[*n].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)));
    let rows: Vec<usize> = match (alone, node) {
        (Some(n), _) => vec![n],
        (None, Some(n)) => project.parts_in(n).into_iter().filter(|i| project.visible(*i) && !o.without.contains(i)).collect(),
        (None, None) => (0..project.nodes.len()).filter(|i| matches!(project.nodes[*i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && project.visible(*i) && !o.without.contains(i)).collect(),
    };
    for i in rows {
        let Kind::Part(d) = &project.nodes[project.owner(i)].kind else { continue };
        if d.part.is_none() {
            continue;
        }
        let ((points, triangles), threaded) = soup(d, o)?;
        real += threaded as usize;
        let (t, s) = if alone.is_some() { (crate::project::ID, [0.0; 3]) } else { project.pose_of(i) };
        let put = |q: [f64; 3]| {
            let r = apply(&t, q);
            let r = [r[0] + s[0], r[1] + s[1], r[2] + s[2]];
            if alone.is_some() { r } else { apply(&o.turn, r) }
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
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-300);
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
    Ok((out, tris.len(), real))
}
