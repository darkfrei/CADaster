// THE NET OF TRIANGLES OVER THE BODIES (0.0.82): set view.mesh_lines off|stl|screen, the button Mesh in the tab View > Show.
//
//   screen   the triangles that are drawn right now (screen.rs: they change with the size of the part on the screen)
//   stl      the triangles that `stl file` writes with the stl.* settings of now. Making them takes up to some seconds, so the window
//            does it in a thread after a rest; a script and a picture for a file wait
//
// Off: nothing is made and nothing is looked at. Nothing here goes into the log or a file.
use crate::app::App;
use crate::doc::Doc;
use crate::model::Part;
use crate::project::{Kind, ID};
use crate::stl::Options;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

/// the lines, a dark blue
const COLOR: u32 = 0x142850;
/// a side shorter than this on the screen is drawn weaker, so that a fine net does not become one dark spot, pixels
const CLEAR: f64 = 11.0;

/// a net and what there is to say of it
pub(crate) struct Shown {
    points: Vec<[f64; 3]>,
    triangles: Vec<[u32; 3]>,
    /// two ends, and the triangles beside it (the same one twice at an open border)
    edges: Vec<[u32; 4]>,
    words: String,
}

impl Shown {
    fn new(points: Vec<[f64; 3]>, triangles: Vec<[u32; 3]>) -> Shown {
        let mut at: HashMap<(u32, u32), [u32; 4]> = HashMap::with_capacity(triangles.len() * 3 / 2);
        for (i, t) in triangles.iter().enumerate() {
            for k in 0..3 {
                let (a, b) = (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]));
                at.entry((a, b)).and_modify(|e| e[3] = i as u32).or_insert([a, b, i as u32, i as u32]);
            }
        }
        let mut edges: Vec<[u32; 4]> = at.into_values().collect();
        edges.sort_unstable();
        let s = cadaster_kernel::shape_of(&points, &triangles, &|_| true);
        let words = format!("{} triangles, the worst {:.1} times longer than high (1: equal sides), at most {} at a corner", s.triangles, s.aspect_max, s.most_at_a_point);
        Shown { points, triangles, edges, words }
    }
}

/// a net that is being made or is there (None in it: refused)
type Made = Arc<Mutex<Option<Option<Arc<Shown>>>>>;

/// what App keeps of it
#[derive(Default)]
pub(crate) struct Nets {
    /// by row that owns the body: its mark (the meshes it is drawn with: a changed body has new ones), the settings, the net
    stl: RefCell<HashMap<usize, (crate::screen::Kept, String, Made)>>,
    /// by row: the triangles of the screen it was made of
    screen: RefCell<HashMap<usize, ((usize, usize), Rc<Shown>)>>,
}

fn make(d: &Doc, o: &Options) -> Option<Arc<Shown>> {
    crate::stl::own_net(d, o).ok().map(|(p, t)| Arc::new(Shown::new(p, t)))
}

impl App {
    /// "stl", "screen" or None
    pub(crate) fn mesh_lines(&self) -> Option<&str> {
        Some(self.set.s("view.mesh_lines")).filter(|s| matches!(*s, "stl" | "screen"))
    }

    /// the button: off, stl, screen, off
    pub(crate) fn mesh_lines_next(&mut self) {
        let next = match self.mesh_lines() {
            None => "stl",
            Some("stl") => "screen",
            _ => "off",
        };
        if self.swin.files {
            self.switch_setting("view.mesh_lines", next);
        } else {
            self.set.put_quiet("view.mesh_lines", next);
            self.note = said(next);
        }
    }

    fn mesh_options(&self) -> (Options, String) {
        let o = self.stl_options();
        let key = format!("{} {} {} {} {} {} {} {} {}", o.angle, o.chord, o.threads, o.clearance, o.vase_net, o.edge, o.even_flats, o.regular, o.grade);
        (o, key)
    }

    // the net of the STL file of a row's body; begun now when it is not there: here (`wait`), else in a thread (`start`), else not
    fn stl_net(&self, i: usize, wait: bool, start: bool) -> Option<Made> {
        let i = self.project.owner(i);
        let Kind::Part(d) = &self.project.nodes.get(i)?.kind else { return None };
        let mark = d.part.as_ref()?.screen.clone();
        let (o, key) = self.mesh_options();
        let mut nets = self.mesh_nets.stl.borrow_mut();
        if let Some((m, k, made)) = nets.get(&i) {
            if Arc::ptr_eq(m, &mark) && *k == key {
                return Some(made.clone());
            }
        }
        if !wait && !start {
            return None;
        }
        let made: Made = Arc::default();
        nets.insert(i, (mark, key, made.clone()));
        drop(nets);
        if wait {
            *made.lock().ok()? = Some(make(d, &o));
        } else {
            let (d, to) = (d.clone(), made.clone());
            crate::screen::beside(move || {
                let net = make(&d, &o);
                if let Ok(mut m) = to.lock() {
                    *m = Some(net);
                }
            });
        }
        Some(made)
    }

    fn mesh_rows(&self) -> Vec<usize> {
        (0..self.project.nodes.len()).filter(|i| matches!(self.project.nodes[*i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_)) && !self.project.is_sketch(*i) && self.project.visible(*i) && self.in_window(*i)).collect()
    }

    /// makes the nets that the picture lacks: all of them now (`wait`), or the next one in a thread
    pub(crate) fn mesh_lines_make(&self, wait: bool) {
        if self.mesh_lines() != Some("stl") {
            return;
        }
        for i in self.mesh_rows() {
            if wait {
                self.stl_net(i, true, false);
            } else if self.stl_net(i, false, false).is_none() {
                self.stl_net(i, false, true);
                break;
            }
        }
    }

    /// the lines of a row; `p`: the body as it is drawn, at its place
    pub(crate) fn mesh_lines_paint(&self, c: &mut crate::view::Canvas, i: usize, p: &Part) {
        let Some(which) = self.mesh_lines() else { return };
        let (w, h) = self.size;
        let body = crate::view::shade(self.color_of(i), self.brightness_of(i));
        // the net lies within its chord of the body, and so does the picture: the lines stand that far in front
        let lift = 1.0 + 2.0 * crate::stl_ask::deviation(&self.set) * self.view.scale(w, h);
        let mut lines = |s: &Shown, at: &[[f64; 3]]| {
            let q: Vec<[f64; 3]> = at.iter().map(|p| self.view.at(p, w, h)).collect();
            // the sides towards the eye (y goes down on the screen)
            let front: Vec<bool> = s.triangles.iter().map(|t| {
                let [a, b, d] = t.map(|k| q[k as usize]);
                (b[0] - a[0]) * (d[1] - a[1]) - (b[1] - a[1]) * (d[0] - a[0]) < 0.0
            }).collect();
            for [a, b, t, u] in &s.edges {
                if front[*t as usize] || front[*u as usize] {
                    let (a, b) = (q[*a as usize], q[*b as usize]);
                    let k = ((a[0] - b[0]).hypot(a[1] - b[1]) / CLEAR).clamp(0.12, 1.0);
                    c.line(a, b, crate::view::blend(body, COLOR, k), Some(lift), false);
                }
            }
        };
        if which == "screen" {
            let s = self.screen_net(i, p);
            lines(&s, &p.points);
            return;
        }
        let Some(net) = self.stl_net(i, false, false).and_then(|m| m.lock().ok().and_then(|m| m.clone()).flatten()) else { return };
        let (turn, shift) = self.project.pose_of(i);
        if (turn, shift) == (ID, [0.0; 3]) {
            return lines(&net, &net.points);
        }
        let at: Vec<[f64; 3]> = net.points.iter().map(|q| {
            let r = crate::project::apply(&turn, *q);
            [0, 1, 2].map(|k| r[k] + shift[k])
        }).collect();
        lines(&net, &at);
    }

    // the triangles of the screen with their sides
    fn screen_net(&self, i: usize, p: &Part) -> Rc<Shown> {
        let key = (p.triangles.as_ptr() as usize, p.triangles.len());
        let mut nets = self.mesh_nets.screen.borrow_mut();
        // (another list may lie at the same place in memory later: its first and last triangles are compared too)
        if let Some((k, s)) = nets.get(&i) {
            if *k == key && s.triangles == p.triangles {
                return s.clone();
            }
        }
        let s = Rc::new(Shown::new(p.points.clone(), p.triangles.clone()));
        nets.insert(i, (key, s.clone()));
        s
    }

    /// for the status line: the net of the active part; empty while the mode is off
    pub(crate) fn mesh_lines_words(&self) -> String {
        let Some(which) = self.mesh_lines() else { return String::new() };
        if !self.project.has_part() {
            return String::new();
        }
        let i = self.project.part;
        let words = if which == "screen" {
            self.mesh_nets.screen.borrow().get(&i).map(|x| x.1.words.clone()).unwrap_or(String::from("not in the picture"))
        } else {
            match self.stl_net(i, false, false).and_then(|m| m.lock().ok().map(|m| m.clone())) {
                Some(Some(Some(s))) => s.words.clone(),
                Some(Some(None)) => String::from("none can be made"),
                _ => String::from("being made"),
            }
        };
        format!("mesh {}: {words}", if which == "stl" { "of the STL" } else { "of the screen" })
    }
}

/// the answer to the switch
pub(crate) fn said(v: &str) -> String {
    String::from(match v {
        "stl" => "the triangles that an STL file gets are drawn over the bodies (with the stl.* settings of now)",
        "screen" => "the triangles of the picture are drawn over the bodies: they change with the size on the screen",
        _ => "the triangles are not drawn",
    })
}

#[cfg(test)]
mod tests {
    use crate::app::App;
    use crate::settings::Settings;

    fn lines(a: &App) -> usize {
        a.frame().lines.len()
    }

    #[test]
    fn the_net_is_drawn_and_told_and_costs_nothing_when_off() {
        let mut a = App::new(Settings::defaults());
        a.script("size 900 700; rect from -10 -10 to 10 10; extrude height 8; fillet radius 2 edge 0").unwrap();
        a.screen_now(&a.view, a.size);
        let off = lines(&a);
        assert!(a.mesh_lines_words().is_empty() && a.mesh_nets.stl.borrow().is_empty());
        a.mesh_lines_next();
        assert_eq!(a.mesh_lines(), Some("stl"));
        // not made by painting alone
        assert_eq!(lines(&a), off);
        assert!(a.mesh_lines_words().contains("being made"), "{}", a.mesh_lines_words());
        a.screen_now(&a.view, a.size);
        assert!(lines(&a) > off);
        let o = a.stl_options();
        let n = crate::stl::write(&a.project, Some(a.project.part), &o).unwrap().1;
        assert!(a.mesh_lines_words().contains(&format!("{n} triangles")), "{} {n}", a.mesh_lines_words());
        // other settings, another net
        a.set.put_quiet("stl.edge_mm", "3");
        assert!(a.mesh_lines_words().contains("being made"));
        a.mesh_lines_next();
        assert_eq!(a.mesh_lines(), Some("screen"));
        assert!(lines(&a) > off && a.mesh_lines_words().contains("of the screen"));
        a.mesh_lines_next();
        assert_eq!(lines(&a), off);
        assert!(!a.run("set view.mesh_lines yes") && a.note.starts_with('!'), "{}", a.note);
    }
}
