// WHICH EXACT SURFACES A MESH IS MADE OF, SHOWN: `mesh.surfaces row "Boat.1"`. Every triangle of an STL file goes to a patch, every patch is a
// plane, a cylinder, a cone, a sphere, a torus, or free (kernel mesh_surfaces.rs: how they are found, and when a kind is believed).
// A question: nothing is made and nothing is kept in the project. The answer in words; in the window the mesh in one colour for each kind, with
// a legend, and the patch under the mouse says what it is.
//
//   Surfaces          the state: what is shown, and the search that runs beside the window
//   App::mesh_surfaces     the command. In a window a large mesh is looked through in a thread (`tick` takes the answer), else at once
//   words             the answer
//   App::surfaces_painted, surfaces_legend, surfaces_hover     the picture
use crate::app::App;
use crate::model::Part;
use crate::pairs::{self, Form, NO, REST};
use crate::project::apply;
use crate::view::Canvas;
use cadaster_kernel::{find_surfaces_unless, Net, NetPatch, NetSurfaces, Surface, SurfaceAsk};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

type V3 = [f64; 3];
type Pose = ([V3; 3], V3);

const FORM: Form = Form {
    cmd: "mesh.surfaces",
    example: "mesh.surfaces row \"Boat.1\"   or   mesh.surfaces file \"C:\\meshes\\boat.stl\" within 0.01   or   mesh.surfaces off   (which planes, cylinders, cones, spheres and tori the triangles of a mesh lie on; within: how far a corner may lie off, in mm, else measured from the mesh; bend: neighbours that bend by more degrees are different faces, else 40; off: the colours go)",
    names: &[("row", 1), ("file", REST), ("scale", 1), ("within", 1), ("bend", 1), ("off", 0)],
    repeat: NO,
    text: &["row", "file"],
};

/// the line of the menu of a mesh
pub(crate) const MENU: &str = "Exact surfaces of it (colours)";

/// the kinds in the order of the legend: the word, its plural, the colour
const KINDS: [(&str, &str, &str); 6] = [
    ("plane", "planes", "surface_plane"),
    ("cylinder", "cylinders", "surface_cylinder"),
    ("cone", "cones", "surface_cone"),
    ("sphere", "spheres", "surface_sphere"),
    ("torus", "tori", "surface_torus"),
    ("free", "free", "surface_free"),
];

fn kind(p: &NetPatch) -> usize {
    match p.surface {
        Some(Surface::Plane { .. }) => 0,
        Some(Surface::Cylinder { .. }) => 1,
        Some(Surface::Cone { .. }) => 2,
        Some(Surface::Sphere { .. }) => 3,
        Some(Surface::Torus { .. }) => 4,
        _ => 5,
    }
}

/// what was found in a mesh that is shown
struct Shown {
    row: String,
    found: Arc<NetSurfaces>,
    /// the triangles of the mesh as it stands now, by kind, with the borders of the patches; made when it is drawn
    picture: RefCell<Option<(Arc<Part>, Arc<Part>)>>,
}

/// a search that runs beside the window
struct Run {
    row: String,
    pose: Pose,
    stop: Arc<AtomicBool>,
    #[allow(clippy::type_complexity)]
    out: Arc<Mutex<Option<NetSurfaces>>>,
    thread: std::thread::JoinHandle<()>,
}

#[derive(Default)]
pub(crate) struct Surfaces {
    shown: Option<Shown>,
    run: Option<Run>,
    /// the patch under the mouse
    under: Option<u32>,
}

// ---------------------------------------------------------------- words

/// a number of a surface: to three places behind the point, or as exactly as the tolerance has it
fn number(v: f64, within: f64) -> String {
    let ten = 10f64.powi((2.0 - within.log10()).floor().clamp(3.0, 6.0) as i32 - 1);
    crate::doc::short((v * ten).round() / ten + 0.0)
}

fn numbers(v: V3, within: f64) -> String {
    v.map(|x| number(x, within)).join(" ")
}

/// a direction points along the positive side of its largest number
fn way(d: V3) -> String {
    let most = d.into_iter().max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(1.0);
    d.map(|x| crate::doc::short((x * most.signum() * 1e4).round() / 1e4 + 0.0)).join(" ")
}

/// what a patch is, in one line; `pose`: where its mesh stands
fn patch_words(p: &NetPatch, within: f64, (t, s): &Pose, long: bool) -> String {
    let put = |q: V3| { let r = apply(t, q); [0, 1, 2].map(|k| r[k] + s[k]) };
    let n = |v: f64| number(v, within);
    let hollow = if p.outward { "" } else { ", hollow" };
    let axis = |o: V3, d: V3| if long { format!(", axis {} through {}", way(apply(t, d)), numbers(put(o), within)) } else { String::new() };
    match &p.surface {
        Some(Surface::Plane { normal, .. }) if long => format!("plane, looks along {}, at {}", apply(t, *normal).map(|x| crate::doc::short((x * 1e4).round() / 1e4 + 0.0)).join(" "), numbers(put(p.at), within)),
        Some(Surface::Plane { .. }) => String::from("plane"),
        Some(Surface::Cylinder { origin, axis: d, radius }) => format!("cylinder, radius {}{hollow}{}", n(*radius), axis(*origin, *d)),
        Some(Surface::Cone { origin, axis: d, radius, half_angle }) => format!("cone, half angle {} deg, radius {} in its middle{hollow}{}", crate::doc::short((half_angle.to_degrees() * 1e3).round() / 1e3), n(*radius), axis(*origin, *d)),
        Some(Surface::Sphere { origin, radius, .. }) => format!("sphere, radius {}{hollow}{}", n(*radius), if long { format!(", middle {}", numbers(put(*origin), within)) } else { String::new() }),
        Some(Surface::Torus { origin, axis: d, major, minor }) => match *major < 0.0 {
            true => format!("torus, an arc of radius {} whose middle lies {} beyond the axis{hollow}{}", n(*minor), n(-major), axis(*origin, *d)),
            false => format!("torus, radii {} and {}{hollow}{}", n(*major), n(*minor), axis(*origin, *d)),
        },
        _ => String::from(if long { "free: none of these surfaces fits" } else { "free" }),
    }
}

/// where the tolerance comes from
fn noise_words(r: &NetSurfaces) -> String {
    let n = &r.noise;
    let within = crate::project::underlay::cut(n.within);
    let flat = n.flat.map(|f| (f * 1e6).ceil() / 1e6).filter(|f| *f > 0.0).map(crate::project::underlay::cut);
    let why = match (n.given, n.grid, flat) {
        (true, Some(g), _) => format!("as given; the coordinates are rounded to steps of {}", crate::project::underlay::cut(g)),
        (true, ..) => String::from("as given"),
        (_, Some(g), None) => format!("measured: the coordinates are rounded to steps of {}", crate::project::underlay::cut(g)),
        (_, Some(g), Some(f)) => format!("measured: the coordinates are rounded to steps of {}, corners of flat faces lie up to {f} off", crate::project::underlay::cut(g)),
        (_, None, Some(f)) => format!("measured: the coordinates are not rounded to a grid, corners of flat faces lie up to {f} off"),
        _ => String::from("measured: the coordinates are not rounded to a grid, this is what the digits of such a file allow"),
    };
    format!("tolerance {within} mm ({why})")
}

/// the answer: how many patches of every kind, their share of the area, the tolerance, the largest patches
fn words(name: &str, r: &NetSurfaces, pose: &Pose) -> String {
    let all: f64 = r.patches.iter().map(|p| p.area).sum();
    let share = |a: f64| format!("{:.1} %", 100.0 * a / all.max(f64::MIN_POSITIVE));
    let mut out = vec![format!("{name}: {} triangles on {} patches; {}", r.patch_of.len(), r.patches.len(), noise_words(r))];
    let mut kinds = vec![];
    for (k, w) in KINDS.iter().enumerate() {
        let of: Vec<&NetPatch> = r.patches.iter().filter(|p| kind(p) == k).collect();
        if !of.is_empty() {
            kinds.push(format!("{} {} ({} of the area)", of.len(), if of.len() == 1 { w.0 } else { w.1 }, share(of.iter().map(|p| p.area).sum())));
        }
    }
    out.push(kinds.join(", "));
    for (k, p) in r.patches.iter().take(gn!(display.surfaces_told, usize)).enumerate() {
        let off = if p.surface.is_some() { format!(", corners off by {} mm at most", crate::project::underlay::cut((p.most * 1e5).ceil() / 1e5)) } else { String::new() };
        out.push(format!("{}: {}, {} mm2 ({}){off}", k + 1, patch_words(p, r.noise.within, pose, true), crate::doc::short((p.area * 100.0).round() / 100.0), share(p.area)));
    }
    if r.patches.len() > gn!(display.surfaces_told, usize) {
        out.push(format!("and {} smaller ones", r.patches.len() - gn!(display.surfaces_told, usize)));
    }
    out.join("\n")
}

// ---------------------------------------------------------------- the command

impl App {
    /// `mesh.surfaces`: a question, not a step of the project
    pub(crate) fn mesh_surfaces(&mut self, cmd: &str) -> bool {
        self.project.selection = self.selected_labels();
        match self.surfaces_asked(cmd) {
            Ok(said) => {
                self.note = said;
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    fn surfaces_asked(&mut self, cmd: &str) -> Result<String, String> {
        let args = pairs::tokens(cmd);
        let p = pairs::parse(&FORM, &args[1..])?;
        if p.has("off") {
            let was = self.surfaces.shown.take().map(|s| s.row);
            self.surfaces_stop();
            self.surfaces.under = None;
            return Ok(was.map_or(String::from("no mesh is shown in the colours of its surfaces"), |r| format!("{r} has its own colour again")));
        }
        let number = |n: &str, most: f64| p.one(n).map(|t| t.replace(',', ".").parse::<f64>().ok().filter(|v| *v > 0.0 && *v <= most).ok_or_else(|| pairs::refuse(&FORM, &format!("{n} is a number above 0, {most} at most")))).transpose();
        let word = |n: &str| p.get(n).map(|v| v.join(" ").trim_matches('"').to_string());
        let mut ask = SurfaceAsk { within: number("within", 10.0)?, ..SurfaceAsk::default() };
        if let Some(b) = number("bend", 90.0)? {
            ask.bend_deg = b;
        }
        let (net, name, pose, row) = self.project.recognise_net(word("row").as_deref(), word("file").as_deref(), number("scale", 1e6)?, "mesh.surfaces")?;
        self.surfaces_stop();
        if row.is_some() && self.builds_beside && net.triangles.len() > gn!(display.surfaces_beside, usize) {
            let said = format!("{name}: looking for its surfaces in {} triangles; go on, the colours come when it is done (mesh.surfaces off: stop)", net.triangles.len());
            return self.surfaces_beside(net, name, pose, ask).then_some(said).ok_or_else(|| String::from("mesh.surfaces: no thread can be started"));
        }
        let r = find_surfaces_unless(&net, &ask, &|| false).ok_or("mesh.surfaces: it was stopped")?;
        let said = words(&name, &r, &pose);
        if row.is_some() {
            self.surfaces.shown = Some(Shown { row: name, found: Arc::new(r), picture: RefCell::new(None) });
        }
        Ok(said)
    }

    fn surfaces_beside(&mut self, net: Net, row: String, pose: Pose, ask: SurfaceAsk) -> bool {
        let (stop, out) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(None)));
        let (s, o) = (stop.clone(), out.clone());
        let work = move || {
            let r = find_surfaces_unless(&net, &ask, &|| s.load(Ordering::Relaxed));
            *o.lock().unwrap_or_else(|e| e.into_inner()) = r;
        };
        let thread = std::thread::Builder::new().name(String::from("surfaces")).spawn(work);
        self.surfaces.run = thread.ok().map(|thread| Run { row, pose, stop, out, thread });
        self.surfaces.run.is_some()
    }

    // (it ends by itself soon; nobody waits for it)
    fn surfaces_stop(&mut self) {
        if let Some(r) = self.surfaces.run.take() {
            r.stop.store(true, Ordering::Relaxed);
        }
    }

    /// the lines of the menu of a mesh, a button: the colours come, or go when this mesh has them
    pub(crate) fn mesh_surfaces_switch(&mut self, row: usize) {
        let name = self.project.nodes[row].name.clone();
        match self.surfaces.shown.as_ref().is_some_and(|s| s.row == name) {
            true => self.run("mesh.surfaces off"),
            false => self.run(&format!("mesh.surfaces row \"{name}\"")),
        };
    }
}

/// the window looks whether the search is over: must it draw, and when does it look again
pub(crate) fn tick(app: &mut App) -> (bool, Option<Instant>) {
    let Some(r) = &app.surfaces.run else { return (false, None) };
    if !r.thread.is_finished() {
        return (false, Some(Instant::now() + Duration::from_millis(gn!(time.behind_look, u64))));
    }
    let Some(r) = app.surfaces.run.take() else { return (false, None) };
    let _ = r.thread.join();
    let found = r.out.lock().unwrap_or_else(|e| e.into_inner()).take();
    match found {
        // (the mesh may be gone by now)
        Some(f) if app.project.find(&r.row).is_ok() => {
            app.note = words(&r.row, &f, &r.pose);
            app.surfaces.shown = Some(Shown { row: r.row, found: Arc::new(f), picture: RefCell::new(None) });
        }
        Some(_) => {}
        None => app.note = format!("! mesh.surfaces: the search in {} broke off", r.row),
    }
    (true, None)
}

// ---------------------------------------------------------------- the picture

impl App {
    /// a mesh in the colours of its surfaces: the triangles by kind, and the colour of each kind. None: it has its own colour
    pub(crate) fn surfaces_painted(&self, row: usize, now: &Arc<Part>, bright: f64) -> Option<(Arc<Part>, Vec<(u32, u32)>)> {
        let s = self.surfaces.shown.as_ref().filter(|s| s.row == self.project.nodes[row].name && s.found.patch_of.len() == now.triangles.len())?;
        let mut kept = s.picture.borrow_mut();
        if !kept.as_ref().is_some_and(|k| Arc::ptr_eq(&k.0, now)) {
            let of = &s.found.patch_of;
            let mut p = (**now).clone();
            p.face_of = of.iter().map(|k| kind(&s.found.patches[*k as usize]) as u32).collect();
            // a side between two patches is a line
            let mut sides: std::collections::HashMap<(u32, u32), u32> = Default::default();
            for (t, k) in p.triangles.iter().zip(of) {
                for j in 0..3 {
                    let (a, b) = (t[j], t[(j + 1) % 3]);
                    if sides.insert((a.min(b), a.max(b)), *k).is_some_and(|o| o != *k) {
                        p.edges.push(vec![a, b]);
                    }
                }
            }
            p.seams = Default::default();
            *kept = Some((now.clone(), Arc::new(p)));
        }
        let colours = KINDS.iter().enumerate().map(|(k, w)| (k as u32, crate::view::shade(self.col(w.2), bright))).collect();
        kept.as_ref().map(|k| (k.1.clone(), colours))
    }

    // the mesh that has the colours, when it can be seen
    fn surfaces_row(&self) -> Option<(usize, &Shown)> {
        let s = self.surfaces.shown.as_ref()?;
        let i = self.project.nodes.iter().position(|n| n.name == s.row).filter(|i| self.project.visible(*i))?;
        (self.project.mesh_shown(i)?.triangles.len() == s.found.patch_of.len()).then_some((i, s))
    }

    /// the kinds with their colours, how many patches and how much of the area
    pub(crate) fn surfaces_legend(&self, c: &mut Canvas) {
        let Some((_, s)) = self.surfaces_row() else { return };
        let all: f64 = s.found.patches.iter().map(|p| p.area).sum();
        let mut rows = vec![];
        for (k, w) in KINDS.iter().enumerate() {
            let of: Vec<f64> = s.found.patches.iter().filter(|p| kind(p) == k).map(|p| p.area).collect();
            if !of.is_empty() {
                rows.push((self.col(w.2), if of.len() == 1 { w.0 } else { w.1 }, of.len(), 100.0 * of.iter().sum::<f64>() / all.max(f64::MIN_POSITIVE)));
            }
        }
        let head = format!("Surfaces of {}", s.row);
        let foot = format!("tolerance {} mm", crate::project::underlay::cut(s.found.noise.within));
        let (wide, line) = (gn!(display.surfaces_legend).max(crate::letters::wide(&head).max(crate::letters::wide(&foot)) + 20.0), gn!(panel.list_row));
        let tall = line * (rows.len() + 2) as f64 + 10.0;
        let (x, y) = (self.tree_w() + 10.0, self.size.1 as f64 - tall - gn!(display.surfaces_legend_up));
        self.note_box(c, (x, y, wide, tall));
        c.letters(x as isize + 10, y as isize + 5, &crate::letters::fit_dots(&head, wide - 20.0), self.col("text"));
        for (k, (colour, word, count, share)) in rows.iter().enumerate() {
            let at = y + 5.0 + line * (k + 1) as f64;
            c.round(x + 10.0, at + 2.0, 12.0, 12.0, 2.0, *colour);
            c.letters(x as isize + 30, at as isize, word, self.col("text"));
            c.letters_end(x + wide * 0.68, at as isize, &count.to_string(), self.col("text"));
            c.letters_end(x + wide - 10.0, at as isize, &format!("{share:.1} %"), self.col("text"));
        }
        c.letters(x as isize + 10, (y + 5.0 + line * (rows.len() + 1) as f64) as isize, &foot, self.col("text_dim"));
    }

    /// the patch under this place of the window (a body in front of it hides it)
    fn surface_under(&self, sx: f64, sy: f64) -> Option<u32> {
        let (i, s) = self.surfaces_row()?;
        let part = self.project.mesh_shown(i)?;
        let (w, h) = self.size;
        let pts: Vec<V3> = part.points.iter().map(|q| self.view.at(q, w, h)).collect();
        let mut best: Option<(f64, usize)> = None;
        for (n, t) in part.triangles.iter().enumerate() {
            let [a, b, c] = t.map(|k| pts[k as usize]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            if area.abs() < num!(area.zero.sheet_app) {
                continue;
            }
            let u = ((b[0] - sx) * (c[1] - sy) - (b[1] - sy) * (c[0] - sx)) / area;
            let v = ((c[0] - sx) * (a[1] - sy) - (c[1] - sy) * (a[0] - sx)) / area;
            let z = u * a[2] + v * b[2] + (1.0 - u - v) * c[2];
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && best.is_none_or(|k| z > k.0) {
                best = Some((z, n));
            }
        }
        let (z, n) = best?;
        self.pick_front(sx, sy).is_none_or(|b| b.0 < z).then(|| s.found.patch_of[n])
    }

    /// the mouse moved: is another patch under it now
    pub(crate) fn surfaces_moved(&mut self, sx: f64, sy: f64, free: bool) -> bool {
        if self.surfaces.shown.is_none() {
            return false;
        }
        let now = if free { self.surface_under(sx, sy) } else { None };
        // (the words stand beside the mouse: they go with it)
        std::mem::replace(&mut self.surfaces.under, now) != now || now.is_some()
    }

    /// what the patch under the mouse is
    pub(crate) fn surfaces_words(&self) -> Option<String> {
        let (i, s) = self.surfaces_row()?;
        let p = s.found.patches.get(self.surfaces.under? as usize)?;
        Some(format!("{}, {} mm2", patch_words(p, s.found.noise.within, &self.project.pose_of(i), false), crate::doc::short((p.area * 100.0).round() / 100.0)))
    }

    pub(crate) fn surfaces_hover(&self, c: &mut Canvas) {
        if let Some(text) = self.surfaces_words() {
            let (x, y) = self.mouse_at();
            self.tip_box(c, x + 14.0, y + 14.0, &text, self.col("text"));
        }
    }
}

#[cfg(test)]
#[path = "surfaces_view_tests.rs"]
mod tests;
