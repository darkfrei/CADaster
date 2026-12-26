// THE TRIANGLES OF THE SCREEN. A body carries one mesh of its own (`Part.points` ...): it is made with the body, at a chord that is a part
// of its size, and everything asks it: picking, measuring, the numbers of the tree, sections of a sketch. What is DRAWN is chosen here:
//
//   level 0    the chord of the body; +1, +2 ... half of it each time, -1, -2 ... twice
//   which      every part by its own size on the screen: the chord in pixels stays under view.mesh_pixels
//   what       a vase: its regular net with the normals of the laws (kernel vase_skin); a body with free-form walls, screws, balls and
//              rings: its mesh with the normals of the surfaces (kernel surface_normals); all others: their mesh, at level 0 that of the body
//   when       never while the mouse moves: after a rest the missing ones are made in threads beside the window; until then the nearest
//              one that is there is drawn. A script, a picture for a file and a language model wait for them (`screen_now`)
//   not seen   a part outside the window or hidden has nothing made (view.mesh_unseen wait)
//   kept       with the body, shared by its instances (`Part.screen`), until all together are more than KEEP triangles: then those that were
//              not drawn for the longest time go
//
// Nothing here goes into the log, a file or an export.
use crate::app::App;
use crate::model::Part;
use crate::project::{Kind, Pose, ID};
use crate::view::View;
use cadaster_kernel as kernel;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// the starting value of time.picture_look (for tests)
#[allow(dead_code)]
const LOOK: Duration = Duration::from_millis(crate::gui_numbers::default::time::picture_look as u64);

/// the starting value of time.picture_rest (for tests)
#[allow(dead_code)]
const REST: Duration = Duration::from_millis(crate::gui_numbers::default::time::picture_rest as u64);

/// the mouse and the wheel stood still this long
/// how often the window looks whether a thread is ready
/// finer and coarser than this never
const LEVELS: (i32, i32) = (-6, 12);
/// a body with fewer triangles is not worth a coarser mesh
#[allow(dead_code)]
const SMALL: usize = crate::gui_numbers::default::display::small_mesh as usize;
/// all meshes together that stay in memory
#[allow(dead_code)]
const KEEP: usize = crate::gui_numbers::default::display::kept_triangles as usize;
/// two edges of a round corner that are nearer on the screen are drawn as one line, in pixels
#[allow(dead_code)]
const RIDGE: f64 = crate::gui_numbers::default::display::ridge;

/// the meshes of one body
#[derive(Default)]
pub(crate) struct Levels {
    /// None: there is none at this level (too many triangles, or the kernel refused)
    made: BTreeMap<i32, Option<Net>>,
    busy: Option<i32>,
    /// what the body asks for, once it was looked at
    kind: Option<Sort>,
    /// the box round it, in its own coordinates
    extent: Option<[[f64; 3]; 2]>,
}

struct Net {
    part: Arc<Part>,
    /// the picture it was drawn in last
    used: u64,
}

pub(crate) type Kept = Arc<Mutex<Levels>>;

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    /// flat faces and straight edges: one mesh for all sizes
    Flat,
    /// cylinders and cones: the mesh of the body is good at level 0
    Round,
    /// the mean of flat triangles is no good normal there
    Free,
}

/// what App keeps of it
#[derive(Default)]
pub(crate) struct Screen {
    touched: Option<Instant>,
    pictures: Cell<u64>,
    seen_done: usize,
    /// a mesh at the place of a row: of which mesh, where, and it
    placed: RefCell<HashMap<usize, (Arc<Part>, Pose, Arc<Part>)>>,
}

static RUNNING: AtomicUsize = AtomicUsize::new(0);
static DONE: AtomicUsize = AtomicUsize::new(0);

/// a mesh to be made; it holds copies of all it needs
struct Job {
    kept: Kept,
    level: i32,
    chord: f64,
    /// the chord of the mesh of the body
    base: f64,
    /// more triangles are not taken (0: no limit)
    most: usize,
    body: Part,
    vase: Option<(kernel::Outline, kernel::Vase, kernel::Body, bool)>,
}

/// how a part is seen now
struct Seen {
    level: i32,
    in_window: bool,
    /// pixels on the screen from its middle to its far corner
    pixels: f64,
}

/// a body as a row draws it: the part of the row in its own coordinates, or the picture of an open panel
enum From<'a> {
    Row(&'a Part),
    Panel(Rc<Part>),
}

impl From<'_> {
    fn part(&self) -> &Part {
        match self {
            From::Row(p) => p,
            From::Panel(p) => p,
        }
    }
}

fn sort_of(b: &kernel::Body) -> Sort {
    use kernel::{Edge, Surface};
    if kernel::bends_both_ways(b) {
        return Sort::Free;
    }
    let flat = b.faces.iter().all(|f| matches!(f.surface, Surface::Plane { .. })) && b.edges.iter().all(|e| matches!(e, Edge::Line { .. }));
    if flat { Sort::Flat } else { Sort::Round }
}

// a copy without what a picture does not need
pub(crate) fn light(p: &Part) -> Part {
    Part {
        points: p.points.clone(),
        triangles: p.triangles.clone(),
        normals: p.normals.clone(),
        face_of: p.face_of.clone(),
        edges: p.edges.clone(),
        seams: p.seams.clone(),
        folds: Default::default(),
        sorted: p.sorted.clone(),
        screen: Default::default(),
        ridges: p.ridges.clone(),
        volume: p.volume,
        faces: p.faces,
        holes: p.holes,
        not_cut: None,
        tools_failed: p.tools_failed,
        idle: vec![],
        notes: Default::default(),
        undrilled: None,
        middle: p.middle,
        reach: p.reach,
        step: String::new(),
        solid: p.solid.clone(),
        base: p.base,
        flat: None,
        read: p.read.clone(),
        rounds: vec![],
    }
}

// volume and area of a closed mesh, seen from c
fn size_of(points: &[[f64; 3]], triangles: &[[u32; 3]], c: [f64; 3]) -> [f64; 2] {
    triangles.iter().fold([0.0; 2], |s, t| {
        let [p, q, r] = t.map(|i| [0, 1, 2].map(|k| points[i as usize][k] - c[k]));
        let n = [q[1] * r[2] - q[2] * r[1], q[2] * r[0] - q[0] * r[2], q[0] * r[1] - q[1] * r[0]];
        let (a, b) = ([0, 1, 2].map(|k| q[k] - p[k]), [0, 1, 2].map(|k| r[k] - p[k]));
        let m = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        [s[0] + (p[0] * n[0] + p[1] * n[1] + p[2] * n[2]) / 6.0, s[1] + 0.5 * m.iter().map(|x| x * x).sum::<f64>().sqrt()]
    })
}

impl Job {
    /// the mesh, or None: the one of the next level towards 0 is drawn
    fn make(self) -> Option<Part> {
        let p = &self.body;
        if p.solid.faces.len() != p.faces || p.triangles.is_empty() {
            return None;
        }
        let f = p.base;
        let own = |q: &[f64; 3]| [f.u, f.v, f.n].map(|a| (0..3).map(|k| a[k] * (q[k] - f.o[k])).sum::<f64>());
        // the mesh of the body itself, in the coordinates of `solid`
        let as_built = || kernel::Mesh { points: p.points.iter().map(own).collect(), triangles: p.triangles.clone(), face_of: p.face_of.clone(), edges: p.edges.clone() };
        let coarse = f64::INFINITY;
        let meshed = || match (self.level, p.read.is_some()) {
            (0, _) => Some(as_built()),
            (_, false) => Some(p.solid.mesh(self.chord)),
            (l, true) => kernel::mesh_with_screws(&p.solid, self.chord, if l > 0 { num!(mesh.heuristic.mesh_mesh_rel) } else { coarse }).ok(),
        };
        let net = self.vase.as_ref().and_then(|(o, laws, made, alone)| {
            let now = match alone {
                true => None,
                // (the mesh of the body is within any chord that is not finer)
                false => Some(if self.level > 0 { meshed()? } else { as_built() }),
            };
            kernel::vase_skin(o, laws, made, now.as_ref().map(|m| (&p.solid, m)), self.chord, 0.0).ok()
        });
        let (mesh, given, ridges) = match net {
            Some(n) => (n.mesh, n.normals, n.ridges),
            None => (meshed()?, vec![], vec![]),
        };
        if mesh.triangles.is_empty() || mesh.edges.len() != p.edges.len() || (self.most > 0 && mesh.triangles.len() > self.most) {
            return None;
        }
        // a coarser one that is not lighter is none
        if self.level < 0 && mesh.triangles.len() * 5 > p.triangles.len() * 4 {
            return None;
        }
        let mut normals = crate::model::normals_sorted(&mesh);
        for (n, f) in normals.iter_mut().zip(&mesh.face_of) {
            if let Some(kernel::Surface::Plane { normal, .. }) = p.solid.faces.get(*f as usize).map(|f| &f.surface) {
                *n = [normal.map(|v| v as f32); 3];
            }
        }
        let asked = if given.iter().any(Option::is_none) || given.is_empty() { kernel::surface_normals(&p.solid, &mesh) } else { vec![] };
        for (i, n) in normals.iter_mut().enumerate() {
            if let Some(g) = given.get(i).copied().flatten().or_else(|| asked.get(i).copied().flatten()) {
                *n = g.map(|v| v.map(|x| x as f32));
            }
        }
        let normals = normals.iter().map(|t| t.map(|n| [0, 1, 2].map(|i| (f.u[i] * f64::from(n[0]) + f.v[i] * f64::from(n[1]) + f.n[i] * f64::from(n[2])) as f32))).collect();
        let points: Vec<[f64; 3]> = mesh.points.iter().map(|q| f.at(q[0], q[1], q[2])).collect();
        // it is the same body: both lie within their chords of it
        let ([v, a], [w, b]) = (size_of(&p.points, &p.triangles, p.middle), size_of(&points, &mesh.triangles, p.middle));
        if !((v - w).abs() <= 2.0 * (self.chord + self.base) * a.max(b) + 1e-9 * v.abs()) {
            return None;
        }
        Some(Part { points, triangles: mesh.triangles, normals, face_of: mesh.face_of, edges: mesh.edges, ridges, ..self.body })
    }

    fn run(self) {
        let (kept, level) = (self.kept.clone(), self.level);
        let made = self.make().map(|p| Net { part: Arc::new(p), used: 0 });
        if let Ok(mut k) = kept.lock() {
            k.made.insert(level, made);
            k.busy = None;
        };
    }
}

// the chord the mesh of the body was made with, near enough (model.rs and stepin.rs take the size from the edges)
fn base_chord(p: &Part, quality: [f64; 2]) -> f64 {
    (2.0 * p.reach * quality[0]).max(quality[1])
}

impl App {
    fn mesh_adaptive(&self) -> bool {
        self.set.s("view.mesh_adaptive") != "off"
    }

    fn mesh_most(&self) -> f64 {
        self.set.n("view.mesh_most").max(1000.0)
    }

    // the body of a row in its own coordinates, where it stands, and of a vase the document with its numbers
    fn from_of(&self, i: usize) -> Option<(From<'_>, Pose, Option<&crate::doc::Doc>)> {
        if let Some(p) = crate::addons::vase::panel::picture(self, i).or_else(|| crate::addons::gears::panel::picture(self, i)) {
            return Some((From::Panel(p), (ID, [0.0; 3]), None));
        }
        let d = self.project.doc_at(i)?;
        Some((From::Row(d.part.as_ref()?), self.project.pose_of(i), Some(d)))
    }

    // the level a part should have in this view (`w` x `h` pixels), and whether it is in the window
    fn seen(&self, p: &Part, pose: &Pose, view: &View, (w, h): (usize, usize)) -> Seen {
        let scale = view.scale(w, h);
        let r = p.reach * scale;
        let round = p.screen.lock().ok().map(|mut k| *k.extent.get_or_insert_with(|| {
            p.points.iter().fold([[f64::MAX; 3], [f64::MIN; 3]], |b, q| [[0, 1, 2].map(|k| b[0][k].min(q[k])), [0, 1, 2].map(|k| b[1][k].max(q[k]))])
        }));
        // its box on the screen, with room for its lines
        let in_window = round.is_none_or(|b| {
            let c = (0..8).map(|i| {
                let q = crate::project::apply(&pose.0, [0, 1, 2].map(|k| b[i >> k & 1][k]));
                view.at(&[0, 1, 2].map(|k| q[k] + pose.1[k]), w, h)
            });
            let s = c.fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |s, q| [s[0].min(q[0]), s[1].min(q[1]), s[2].max(q[0]), s[3].max(q[1])]);
            s[2] >= -8.0 && s[3] >= -8.0 && s[0] <= w as f64 + 8.0 && s[1] <= h as f64 + 8.0
        });
        if !self.mesh_adaptive() {
            return Seen { level: 0, in_window, pixels: r };
        }
        let chord = base_chord(p, self.project.quality) * scale / self.set.n("view.mesh_pixels").clamp(0.05, 20.0);
        let level = (chord.max(1e-9).log2() - 1e-6).ceil().clamp(LEVELS.0 as f64, LEVELS.1 as f64) as i32;
        Seen { level, in_window, pixels: r }
    }

    // the level that is made for a wish: one that failed goes to the next towards 0. None: the mesh of the body is the one
    fn aim(k: &mut Levels, p: &Part, vase: bool, wish: i32, most: f64) -> Option<i32> {
        let sort = *k.kind.get_or_insert_with(|| sort_of(&p.solid));
        if sort == Sort::Flat || p.triangles.is_empty() {
            return None;
        }
        // half the chord is about twice the triangles; the nearest mesh there is says how many. (Of a vase none may be there yet: a third
        // of those of its faces is a good guess)
        let count = |k: &Levels, l: i32| {
            let near = k.made.iter().filter_map(|(m, n)| Some((*m, n.as_ref()?.part.triangles.len()))).min_by_key(|(m, _)| (l - m).abs());
            let (m, n) = near.unwrap_or((0, if vase { p.triangles.len() / 3 } else { p.triangles.len() }));
            n as f64 * 2f64.powi(l - m)
        };
        let mut l = if wish < 0 && p.triangles.len() < gn!(display.small_mesh, usize) { 0 } else { wish };
        while l > 0 && !matches!(k.made.get(&l), Some(Some(_))) && count(k, l) > 1.3 * most {
            l -= 1;
        }
        loop {
            if l == 0 && sort == Sort::Round && !vase {
                return None;
            }
            match k.made.get(&l) {
                Some(None) if l == 0 => return None,
                Some(None) => l -= l.signum(),
                _ => return Some(l),
            }
        }
    }

    /// is the body of a row in the window at all
    pub(crate) fn in_window(&self, i: usize) -> bool {
        self.from_of(i).is_none_or(|(p, pose, _)| self.seen(p.part(), &pose, &self.view, self.size).in_window)
    }

    /// may a body be under this pixel, or `room` pixels beside it: inside the ball round it (its box fits into it). For picking
    pub(crate) fn ball_holds(&self, p: &Part, sx: f64, sy: f64, room: f64) -> bool {
        let (w, h) = self.size;
        let c = self.view.at(&p.middle, w, h);
        (c[0] - sx).hypot(c[1] - sy) <= p.reach * (1.0 + 1e-6) * self.view.scale(w, h) + room
    }

    /// what is drawn for a row in this view: its mesh of the level that fits, or the nearest one there is; None: the mesh of the body
    pub(crate) fn screen_part(&self, i: usize, view: &View, size: (usize, usize)) -> Option<Arc<Part>> {
        let (from, pose, doc) = self.from_of(i)?;
        let p = from.part();
        let wish = self.seen(p, &pose, view, size).level;
        let part = {
            let mut k = p.screen.lock().ok()?;
            let want = Self::aim(&mut k, p, doc.is_some_and(|d| d.vase.is_some()), wish, self.mesh_most())?;
            // the wish, else the nearest finer one, else the nearest coarser one that is not worse than the body itself
            let near = k.made.range(want..).find(|m| m.1.is_some()).or_else(|| k.made.range(0.min(want)..want).rev().find(|m| m.1.is_some() && *m.0 >= 0)).map(|m| *m.0)?;
            let n = k.made.get_mut(&near)?.as_mut()?;
            n.used = self.screen.pictures.get();
            n.part.clone()
        };
        if pose == (ID, [0.0; 3]) {
            return Some(part);
        }
        let mut placed = self.screen.placed.borrow_mut();
        if let Some((of, at, there)) = placed.get(&i) {
            if Arc::ptr_eq(of, &part) && *at == pose {
                return Some(there.clone());
            }
        }
        let mut q = light(&part);
        q.points.iter_mut().for_each(|x| {
            let r = crate::project::apply(&pose.0, *x);
            *x = [0, 1, 2].map(|k| r[k] + pose.1[k]);
        });
        let m = crate::project::apply(&pose.0, q.middle);
        q.middle = [0, 1, 2].map(|k| m[k] + pose.1[k]);
        if pose.0 != ID {
            q.normals.iter_mut().flatten().for_each(|n| *n = crate::project::apply(&pose.0, n.map(f64::from)).map(|v| v as f32));
        }
        let q = Arc::new(q);
        placed.insert(i, (part, pose, q.clone()));
        Some(q)
    }

    // the meshes that are missing for this view, the largest on the screen first; `all`: also of what is not seen
    fn screen_jobs(&self, view: &View, size: (usize, usize), all: bool) -> Vec<Job> {
        let mut out: Vec<(f64, Job)> = vec![];
        for i in 0..self.project.nodes.len() {
            if !matches!(self.project.nodes[i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) || self.project.is_sketch(i) || !(all || self.project.visible(i)) {
                continue;
            }
            // (a sheet that unfolds has a picture of its own)
            if crate::addons::sheet::unfold_play::picture(self, i).is_some() {
                continue;
            }
            let Some((from, pose, doc)) = self.from_of(i) else { continue };
            let p = from.part();
            let seen = self.seen(p, &pose, view, size);
            if !(seen.in_window || all) {
                continue;
            }
            // the numbers of a vase; one that was mirrored goes by its faces
            let vase = doc.and_then(|d| crate::addons::vase::numbers(d.vase.as_ref()?, d));
            let Ok(mut k) = p.screen.lock() else { continue };
            let Some(level) = Self::aim(&mut k, p, vase.is_some(), seen.level, self.mesh_most()) else { continue };
            if k.busy.is_some() || k.made.contains_key(&level) {
                continue;
            }
            k.busy = Some(level);
            drop(k);
            let most = if level > 0 { self.mesh_most() as usize } else { 0 };
            out.push((seen.pixels, Job { kept: p.screen.clone(), level, base: base_chord(p, self.project.quality), chord: base_chord(p, self.project.quality) * 0.5f64.powi(level), most, body: light(p), vase }));
        }
        out.sort_by(|a, b| b.0.total_cmp(&a.0));
        out.into_iter().map(|x| x.1).collect()
    }

    /// makes all that this view lacks, now (a script, a picture for a file, a language model)
    pub(crate) fn screen_now(&self, view: &View, size: (usize, usize)) {
        // (a level that fails asks for the next one)
        for _ in 0..(LEVELS.1 - LEVELS.0) {
            let jobs = self.screen_jobs(view, size, false);
            if jobs.is_empty() {
                break;
            }
            jobs.into_iter().for_each(Job::run);
        }
        self.mesh_lines_make(true);
        self.screen_picture();
    }

    /// a picture is drawn: what is not in it any more may go when room is needed
    pub(crate) fn screen_picture(&self) {
        self.screen.pictures.set(self.screen.pictures.get() + 1);
    }

    /// the mouse, the wheel or a key did something
    pub(crate) fn screen_touched(&mut self) {
        self.screen.touched = Some(Instant::now());
    }

    // over KEEP: the ones that were not drawn for the longest time go
    fn screen_tidy(&self) {
        let mut seen: Vec<Kept> = vec![];
        let mut all: Vec<(u64, usize, usize, i32)> = vec![];
        for n in &self.project.nodes {
            let Kind::Part(d) = &n.kind else { continue };
            let Some(p) = &d.part else { continue };
            if seen.iter().any(|k| Arc::ptr_eq(k, &p.screen)) {
                continue;
            }
            if let Ok(k) = p.screen.lock() {
                all.extend(k.made.iter().filter_map(|(l, m)| m.as_ref().map(|m| (m.used, m.part.triangles.len(), seen.len(), *l))));
            }
            seen.push(p.screen.clone());
        }
        let mut sum: usize = all.iter().map(|a| a.1).sum();
        all.sort();
        for (used, n, k, level) in all {
            if sum <= gn!(display.kept_triangles, usize) || used + 1 >= self.screen.pictures.get() {
                break;
            }
            if let Ok(mut k) = seen[k].lock() {
                k.made.remove(&level);
                sum -= n;
            }
        }
        let count = self.project.nodes.len();
        self.screen.placed.borrow_mut().retain(|i, _| *i < count);
    }
}

/// runs something beside the window; when it is done the window draws again
pub(crate) fn beside(work: impl FnOnce() + Send + 'static) {
    RUNNING.fetch_add(1, Ordering::AcqRel);
    let run = move || {
        let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(work));
        RUNNING.fetch_sub(1, Ordering::AcqRel);
        DONE.fetch_add(1, Ordering::AcqRel);
    };
    if std::thread::Builder::new().name(String::from("net")).spawn(run).is_err() {
        RUNNING.fetch_sub(1, Ordering::AcqRel);
    }
}

/// called whenever the window is about to sleep: starts threads for what the picture lacks once the mouse rested. Whether to draw again,
/// and when to look again
pub(crate) fn wake(app: &mut App, now: Instant) -> (bool, Option<Instant>) {
    let done = DONE.load(Ordering::Acquire);
    let draw = std::mem::replace(&mut app.screen.seen_done, done) != done;
    if let Some(t) = app.screen.touched.map(|t| t + Duration::from_millis(gn!(time.picture_rest, u64))).filter(|t| now < *t) {
        return (draw, Some(t));
    }
    let most = std::thread::available_parallelism().map_or(1, |n| n.get() / 2).clamp(1, 4);
    if RUNNING.load(Ordering::Acquire) < most {
        app.mesh_lines_make(false);
        let all = app.set.s("view.mesh_unseen") == "make";
        let mut jobs = app.screen_jobs(&app.view, app.size, all);
        let room = most - RUNNING.load(Ordering::Acquire).min(most);
        for late in jobs.drain(room.min(jobs.len())..) {
            if let Ok(mut k) = late.kept.lock() {
                k.busy = None;
            }
        }
        if !jobs.is_empty() {
            app.screen_tidy();
        }
        for j in jobs {
            RUNNING.fetch_add(1, Ordering::AcqRel);
            let kept = j.kept.clone();
            let work = move || {
                // (in the delivered program a panic ends it as everywhere; a test goes on)
                let level = j.level;
                let kept = j.kept.clone();
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| j.run())).is_err() {
                    if let Ok(mut k) = kept.lock() {
                        k.made.insert(level, None);
                        k.busy = None;
                    }
                }
                RUNNING.fetch_sub(1, Ordering::AcqRel);
                DONE.fetch_add(1, Ordering::AcqRel);
            };
            if std::thread::Builder::new().name(String::from("mesh")).spawn(work).is_err() {
                RUNNING.fetch_sub(1, Ordering::AcqRel);
                if let Ok(mut k) = kept.lock() {
                    k.busy = None;
                }
            }
        }
    }
    let busy = RUNNING.load(Ordering::Acquire) > 0;
    (draw, busy.then(|| now + Duration::from_millis(gn!(time.picture_look, u64))))
}

/// of the round corners of a part whose two edges run closer than RIDGE pixels in this picture (`pts`: its points there): the edges that are
/// not drawn, and the lines that are drawn for them
pub(crate) fn ridges<'a>(part: &'a Part, pts: &[[f64; 3]]) -> (Vec<u32>, Vec<&'a [u32]>) {
    let (mut out, mut lines) = (vec![], vec![]);
    for (pair, line) in &part.ridges {
        let [Some(a), Some(b)] = pair.map(|e| part.edges.get(e as usize).filter(|e| e.len() > 1)) else { continue };
        let at = |e: &Vec<u32>, x: f64| pts[e[((e.len() - 1) as f64 * x).round() as usize] as usize];
        // (both edges go up; one may be walked the other way)
        let flip = {
            let (p, q) = (part.points[a[0] as usize], [b[0], b[b.len() - 1]].map(|i| part.points[i as usize]));
            let far = |q: [f64; 3]| (0..3).map(|k| (p[k] - q[k]).powi(2)).sum::<f64>();
            far(q[1]) < far(q[0])
        };
        let wide = (0..=8).map(|i| {
            let x = f64::from(i) / 8.0;
            let (p, q) = (at(a, x), at(b, if flip { 1.0 - x } else { x }));
            (p[0] - q[0]).hypot(p[1] - q[1])
        }).fold(0.0, f64::max);
        if wide < gn!(display.ridge) {
            out.extend(pair);
            lines.push(&line[..]);
        }
    }
    (out, lines)
}

/// with CADASTER_MESHES set: how many triangles a picture has and how long it took (scripts; the proof of docs/WORKERS.md)
pub(crate) fn told(what: &str, c: &crate::view::Canvas, since: Instant) {
    if std::env::var_os("CADASTER_MESHES").is_some() {
        eprintln!("{what}: {} triangles of bodies, {:.0} ms", c.solid.len() / 18, since.elapsed().as_secs_f64() * 1e3);
    }
}

/// how many meshes a body has (tests)
#[cfg(test)]
pub(crate) fn count(k: &Kept) -> usize {
    k.lock().map_or(0, |k| k.made.values().flatten().count())
}
