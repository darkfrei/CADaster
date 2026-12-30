// THE ARROW OF SHELL: it sets the thickness of the wall (arrow_value.rs). With an open face it stands at the longest side of its rim
// and lies in that face, where the wall is seen; closed all round it stands on the largest face and goes into the body (side out: out).
// The preview is the shell made on a copy of the rows; it follows the drag while one is made within time.drag_live, else on release.
use super::{Filling, Kind};
use crate::app::App;
use crate::arrow_value::ValueArrow;
use crate::model::Part;
use cadaster_kernel::space;
use std::rc::Rc;
use std::time::{Duration, Instant};

type V3 = [f64; 3];

/// where the arrow of this part stands (its foot, and the way into the wall of a shell that goes inwards)
fn place(p: &Part, open: Option<u32>) -> Option<(V3, V3)> {
    let corners = |t: usize| p.triangles[t].map(|k| p.points[k as usize]);
    let cross = |t: usize| {
        let [a, b, c] = corners(t);
        space::cross(space::sub(b, a), space::sub(c, a))
    };
    let unit = |v: V3| {
        let l = space::dot(v, v).sqrt().max(num!(guard.direction.window));
        v.map(|x| x / l)
    };
    if let Some(face) = open {
        // the sides of its triangles that no other triangle of the face has: the rim
        let key = |q: V3| q.map(|x| (x * num!(output.rounding.window_clean)).round() as i64);
        let mut sides: std::collections::BTreeMap<_, (usize, V3, V3, V3)> = Default::default();
        for t in (0..p.triangles.len()).filter(|&t| p.face_of[t] == face) {
            let q = corners(t);
            for k in 0..3 {
                let (a, b, third) = (q[k], q[(k + 1) % 3], q[(k + 2) % 3]);
                let (i, j) = (key(a), key(b));
                sides.entry((i.min(j), i.max(j))).or_insert((0, a, b, third)).0 += 1;
            }
        }
        let long = |s: &(usize, V3, V3, V3)| (key([space::dist(s.1, s.2), 0.0, 0.0])[0], key([0, 1, 2].map(|i| (s.1[i] + s.2[i]) / 2.0)));
        let (_, a, b, third) = sides.values().filter(|s| s.0 == 1).copied().max_by_key(long)?;
        let foot = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
        let (along, to) = (unit(space::sub(b, a)), space::sub(third, foot));
        let off = space::dot(to, along);
        return Some((foot, unit([0, 1, 2].map(|i| to[i] - along[i] * off))));
    }
    let mut area: std::collections::BTreeMap<u32, (f64, V3, V3)> = Default::default();
    for t in 0..p.triangles.len() {
        let n = cross(t);
        let w = space::dot(n, n).sqrt() / 2.0;
        let q = corners(t);
        let e = area.entry(p.face_of[t]).or_insert((0.0, [0.0; 3], [0.0; 3]));
        e.0 += w;
        e.1 = [0, 1, 2].map(|i| e.1[i] + w * (q[0][i] + q[1][i] + q[2][i]) / 3.0);
        e.2 = [0, 1, 2].map(|i| e.2[i] + n[i]);
    }
    // the largest; of equal ones the one that looks up
    let large = |e: &(&u32, &(f64, V3, V3))| (e.1 .0.round() as i64, (unit(e.1 .2)[2] * 100.0).round() as i64);
    let (&face, &(w, sum, _)) = area.iter().max_by_key(large)?;
    let middle = sum.map(|v| v / w);
    let at = |t: usize| [0, 1, 2].map(|i| corners(t).iter().map(|q| q[i]).sum::<f64>() / 3.0);
    let t = (0..p.triangles.len()).filter(|&t| p.face_of[t] == face).min_by(|&a, &b| space::dist(at(a), middle).total_cmp(&space::dist(at(b), middle)))?;
    Some((at(t), unit(cross(t)).map(|x| 0.0 - x)))
}

impl App {
    pub(super) fn shell_on(&self) -> bool {
        self.filling().is_some_and(|f| f.tool.id == "tool.shell")
    }

    // the field of the thickness
    fn shell_field(f: &Filling) -> Option<usize> {
        f.tool.modes[f.mode].fields.iter().position(|d| matches!(d.kind, Kind::Need(_)))
    }

    // the arrow as the confirmed values of the panel say it
    pub(crate) fn shell_arrow(&self) -> Option<ValueArrow> {
        let f = self.filling().filter(|_| self.shell_on())?;
        let value = crate::typed_entry::number(&f.values[f.mode][Self::shell_field(f)?]).filter(|v| *v > 0.0)?;
        let fields = f.tool.modes[f.mode].fields;
        // `3 "Box.1"`
        let open = fields.iter().zip(&f.values[f.mode]).find(|x| matches!(x.0.kind, Kind::FaceToo) && !x.1.is_empty()).and_then(|x| {
            let (face, row) = x.1.split_once(' ')?;
            Some((self.project.find(row.trim_matches('"')).ok()?, face.parse::<u32>().ok()?))
        });
        let node = match open {
            Some(o) => o.0,
            None => Some(self.project.part).filter(|_| self.project.has_part())?,
        };
        let (foot, dir) = place(self.part_of(node)?, open.map(|o| o.1))?;
        let side = fields.iter().position(|d| matches!(d.kind, Kind::Pick(_))).map_or("0", |k| f.values[f.mode][k].as_str());
        let out = side == "2" || side == "0" && self.project.shell_out;
        Some(ValueArrow { foot, dir: if out { dir.map(|x| 0.0 - x) } else { dir }, value })
    }

    /// the body as the confirmed values make it
    pub(super) fn shell_preview(&mut self) {
        if !self.shell_on() {
            return;
        }
        let since = Instant::now();
        let done = self.form_command().and_then(|cmd| self.project.shell_would(&cmd));
        let slow = since.elapsed() > Duration::from_millis(gn!(time.drag_live, u64));
        let shown = match done {
            Ok(all) => all.into_iter().map(|(r, p)| (r, Rc::new(p))).collect(),
            Err(e) => {
                self.note = format!("! {e}");
                vec![]
            }
        };
        if let Some(f) = self.panel.get_mut::<Filling>() {
            (f.shown, f.slow) = (shown, f.slow || slow);
        }
    }

    /// a body as the shell would make it, for the picture
    pub(crate) fn shell_picture(&self, row: usize) -> Option<Rc<Part>> {
        self.filling()?.shown.iter().find(|s| s.0 == row).map(|s| s.1.clone())
    }

    pub(super) fn shell_arrow_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(a) = self.shell_arrow() else { return false };
        let mut held = Default::default();
        if !a.press(self, &mut held, sx, sy) {
            return false;
        }
        if let Some(f) = self.panel.get_mut::<Filling>() {
            (f.arrow, f.slow) = (held, false);
        }
        (self.hover, self.hover_edge) = (None, None);
        true
    }

    pub(super) fn shell_drag(&mut self, dx: f64, dy: f64) -> bool {
        let Some(a) = self.shell_arrow() else { return false };
        let Some(mut held) = self.panel.get_mut::<Filling>().filter(|f| f.arrow.on).map(|f| std::mem::take(&mut f.arrow)) else { return false };
        let v = a.drag(self, &mut held, dx, dy);
        let Some(f) = self.panel.get_mut::<Filling>() else { return false };
        f.arrow = held;
        let Some(k) = Self::shell_field(f) else { return true };
        let text = crate::doc::short(v);
        if f.values[f.mode][k] != text {
            f.values[f.mode][k] = text;
            if !f.slow {
                self.shell_preview();
            }
        }
        true
    }

    pub(super) fn shell_drop(&mut self) -> bool {
        let held = self.panel.get_mut::<Filling>().is_some_and(|f| std::mem::take(&mut f.arrow.on));
        if held {
            self.shell_preview();
        }
        held
    }
}

#[cfg(test)]
#[path = "shell_arrow_tests.rs"]
mod tests;
