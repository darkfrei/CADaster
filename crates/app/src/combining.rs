// Bodies combined with bodies, and the holes of fasteners: in which ORDER the ways of the kernel are tried, what is
// asked of a result before it is taken, and what the person is told.
//
//   1. the older way (kernel::combine, drill, bore, through_hole): fast, exact, for planes, cylinders and cones;
//   2. a hole with a rounded mouth (repeats.rs, cut_rounded);
//   3. two bodies that stand on each other with one whole face each (kernel::stacked): the halves of an arrow gear;
//   4. the general way (kernel::combine_any, cut_many): any walls, twisted and free-form ones too.
// The next one is asked only when the one before refused for a reason of geometry; where a tool comes near a free-form
// wall the general way is asked first. Every result is checked; the reason of
// the last refusal is what the person reads. The end of the file: which parts may not be exported, because a cut of theirs
// could not be made (setting export.failed_cut).
use crate::app::App;
use crate::model::Drill;
use crate::project::{Kind, Project};
use cadaster_kernel::{self as kernel, Body, Combine, Edge, Refusal, Source, Stop, Surface};
use std::cell::RefCell;

type V3 = [f64; 3];

/// what combining cost in this test: [general booleans run, older ones run, results of the general one checked]
#[cfg(test)]
thread_local! {
    pub(crate) static WORK: std::cell::Cell<[usize; 3]> = const { std::cell::Cell::new([0; 3]) };
}
// counts one of them; nothing outside the tests
fn counted(_k: usize) {
    #[cfg(test)]
    WORK.with(|w| {
        let mut n = w.get();
        n[_k] += 1;
        w.set(n);
    });
}

/// how exactly the faces meet in a body that the general way made (mm)
pub(crate) const MEETS: f64 = 1e-6;
/// a hole goes this far (mm) past a face it begins or ends on, so that no face lies on a face
const HAIR: f64 = 1e-3;

/// the body has twisted walls
fn twisted(b: &Body) -> bool {
    b.faces.iter().any(|f| matches!(f.surface, Surface::Screw { .. })) || b.edges.iter().any(|e| matches!(e, Edge::Helix { .. }))
}

/// the body has free-form walls (the older mesh, measure and drill know them only partly)
pub(crate) fn free_form(b: &Body) -> bool {
    b.faces.iter().any(|f| matches!(f.surface, Surface::Spline(_)))
}

/// a free-form wall of the body lies near one of the solids of the tool (their boxes meet)
fn reaches_free_form(a: &Body, tool: &Body) -> bool {
    let Ok(m) = a.mesh_checked(0.05) else { return true };
    let boxed = |p: &mut dyn Iterator<Item = V3>| p.fold(([f64::MAX; 3], [f64::MIN; 3]), |r: (V3, V3), p| ([0, 1, 2].map(|k| r.0[k].min(p[k])), [0, 1, 2].map(|k| r.1[k].max(p[k]))));
    let tools: Vec<(V3, V3)> = kernel::separate(tool).iter().filter_map(|t| t.mesh_checked(0.05).ok()).map(|t| boxed(&mut t.points.iter().copied())).collect();
    m.triangles.iter().zip(&m.face_of).filter(|(_, f)| matches!(a.faces[**f as usize].surface, Surface::Spline(_))).any(|(t, _)| {
        let b = boxed(&mut t.iter().map(|i| m.points[*i as usize]));
        tools.iter().any(|t| (0..3).all(|k| b.0[k] < t.1[k] + 0.2 && t.0[k] < b.1[k] + 0.2))
    })
}

/// two problems of one part as one text
pub(crate) fn both(a: Option<String>, b: Option<String>) -> Option<String> {
    match (a, b) {
        (Some(a), Some(b)) if a.contains(&b) => Some(a),
        (Some(a), Some(b)) => Some(format!("{a} | {b}")),
        (a, b) => a.or(b),
    }
}

/// what a line brought: the problems of `now` that were not there `before`
pub(crate) fn new_problems(before: &Option<String>, now: &Option<String>) -> Option<String> {
    let had: Vec<&str> = before.iter().flat_map(|b| b.split(" | ")).collect();
    let new: Vec<&str> = now.iter().flat_map(|n| n.split(" | ")).filter(|p| !had.contains(p)).collect();
    (!new.is_empty()).then(|| new.join(" | "))
}

/// what is said of a tool that does not touch the part it is to cut
const IDLE: &str = "cuts nothing out of it: it does not reach it";

/// the problems of a part: tools that could not be had, cuts that could not be made, and tools that do not reach it
pub(crate) fn problems(lost: &Option<String>, names: &[String], p: &crate::model::Part) -> Option<String> {
    let mut idle: Vec<&String> = p.idle.iter().filter_map(|k| names.get(*k)).collect();
    idle.dedup();
    let idle = idle.iter().map(|n| format!("{n} {IDLE}")).collect::<Vec<_>>().join(" | ");
    both(both(lost.clone(), p.not_cut.clone()), (!idle.is_empty()).then_some(idle))
}

/// these problems without the tools that do not reach the part
pub(crate) fn but_idle(problems: Option<String>) -> Option<String> {
    let rest: Vec<&str> = problems.iter().flat_map(|p| p.split(" | ")).filter(|p| !p.ends_with(IDLE)).collect();
    (!rest.is_empty()).then(|| rest.join(" | "))
}

/// the two have the same volume and as many faces: nothing was done to it
pub(crate) fn same_size(a: &Body, b: &Body) -> bool {
    let of = |x: &Body| x.volume_measured().map(|m| m.value);
    a == b || a.faces.len() == b.faces.len() && matches!((of(a), of(b)), (Ok(v), Ok(w)) if (v - w).abs() <= 1e-9 * v.abs())
}

// ---------------------------------------------------------------- one body changed by another

/// the body `a` changed by `tool` (c cut, f fuse, m common), and whether the general way made it. `checked`: one of them has
/// faces the older measure does not know, so its result is checked too; `quality` is that of the triangles. `general`: the
/// general way may be asked (not for a part of several bodies)
pub(crate) fn combined(a: &Body, tool: &Body, how: char, checked: bool, quality: [f64; 2], general: bool) -> Result<(Body, bool), String> {
    let op = match how {
        'c' => Combine::Cut,
        'f' => Combine::Fuse,
        _ => Combine::Common,
    };
    let free = free_form(a) || free_form(tool);
    // on free-form walls the older way needs half a minute to say no: where one is touched the general one comes first
    let mut general_said = None;
    if free && general && (free_form(tool) || reaches_free_form(a, tool)) {
        match remembered(a, tool, how) {
            Ok(b) => return Ok((b, true)),
            Err(s) if !matches!(s.refusal, Refusal::Touching | Refusal::Unsupported) => return Err(refused(s.refusal, Some(&s.text), a, tool)),
            Err(s) => general_said = Some(refused(s.refusal, Some(&s.text), a, tool)),
        }
    }
    counted(1);
    let first = match kernel::combine(a, tool, op) {
        Ok(b) => {
            let fine = if checked || free {
                crate::stepin::combined_well(a, tool, how, &b, quality)
            } else if twisted(a) || twisted(tool) {
                crate::stepin::sound(a, &b, None)
            } else {
                Ok(())
            };
            match fine {
                Ok(()) => return Ok((b, false)),
                Err(e) => e,
            }
        }
        Err(r) => {
            let said = refused(r, None, a, tool);
            if matches!(r, Refusal::NotFinite) || matches!(r, Refusal::Empty | Refusal::Pieces) && !free {
                return Err(said);
            }
            match (how == 'c' && !checked).then(|| crate::project::cut_rounded(a, tool, kernel::GENERAL_TOLERANCE)).flatten() {
                Some(Ok(b)) => return Ok((b, false)),
                Some(Err(e)) => e,
                None => said,
            }
        }
    };
    if let Some(said) = general_said {
        return Err(said);
    }
    if !general {
        return Err(first);
    }
    match remembered(a, tool, how) {
        Ok(b) => Ok((b, true)),
        // the words of a hole with a rounded mouth say more than those of the general way
        Err(s) if first.contains("mouth") => Err(format!("{first} ({})", s.text)),
        Err(s) => Err(refused(s.refusal, Some(&s.text), a, tool)),
    }
}

/// a refusal in words; `text`: what stopped the general way
fn refused(r: Refusal, text: Option<&str>, a: &Body, tool: &Body) -> String {
    let round = match r {
        // (that round faces cannot be cut is true of the older way only: the general one says itself what stopped it)
        Refusal::Unsupported | Refusal::Touching => Some(crate::fillet::hint(a, tool)).filter(|h| text.is_none() || !h.contains("cannot be cut yet")).unwrap_or(""),
        _ => "",
    };
    let words = match (r, text) {
        (Refusal::Empty, _) => String::from("nothing would be left of the part"),
        (Refusal::Pieces, _) => String::from("the part would fall into separate pieces"),
        (Refusal::Touching, None) => String::from("the bodies only touch, or meet too closely to decide: move one a little"),
        (Refusal::Touching, Some(t)) => format!("the bodies only touch, or meet too closely to decide ({t}): move one a little"),
        (Refusal::Unsupported, None) => String::from("the two bodies cannot be combined in this position yet"),
        (Refusal::Unsupported, Some(t)) => format!("the two bodies cannot be combined in this position yet: {t}"),
        (_, None) => String::from("the kernel refused to combine the bodies"),
        (_, Some(t)) => format!("the kernel refused to combine the bodies: {t}"),
    };
    format!("{words}{round}")
}

type Asked = (char, Body, Body, Result<Body, Stop>);
thread_local! {
    /// the last answers of the general way: it takes a second where the older one takes a millisecond, and a part is made
    /// again (for an export, an undo, a change beside it) with the same bodies
    static ANSWERS: RefCell<Vec<Asked>> = const { RefCell::new(vec![]) };
}
const REMEMBERED: usize = 32;

fn remembered(a: &Body, tool: &Body, how: char) -> Result<Body, Stop> {
    let known = ANSWERS.with(|m| m.borrow().iter().find(|x| x.0 == how && x.1 == *a && x.2 == *tool).map(|x| x.3.clone()));
    known.unwrap_or_else(|| {
        let made = in_general(a, tool, how);
        ANSWERS.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= REMEMBERED {
                let _ = m.remove(0);
            }
            m.push((how, a.clone(), tool.clone(), made.clone()));
        });
        made
    })
}

// the ways 3 and 4, and the check of what they made
fn in_general(a: &Body, tool: &Body, how: char) -> Result<Body, Stop> {
    counted(0);
    let made = match how {
        'c' => {
            let tools = kernel::separate(tool);
            if tools.len() > 1 { kernel::cut_many(a, &tools) } else { kernel::combine_any(a, tool, Combine::Cut) }.map(|c| c.body)
        }
        'f' => kernel::stacked(a, tool).or_else(|_| kernel::combine_any(a, tool, Combine::Fuse).map(|c| c.body)),
        _ => kernel::combine_any(a, tool, Combine::Common).map(|c| c.body),
    }?;
    proved(a, Some(tool), how, &made)?;
    Ok(made)
}

/// the kernel's own check of a body the general way made, and a volume that the two bodies allow
fn proved(a: &Body, tool: Option<&Body>, how: char, made: &Body) -> Result<f64, Stop> {
    counted(2);
    let bad = |text: String| Stop { refusal: Refusal::Unsupported, text };
    made.check().map_err(|_| bad(String::from("the faces of the result do not close")))?;
    let m = made.volume_measured().map_err(|_| bad(String::from("the result cannot be measured")))?;
    let of = |b: &Body| b.volume_measured().map(|m| m.value).map_err(|_| bad(String::from("a body cannot be measured")));
    let va = of(a)?;
    let vt = tool.map(of).transpose()?.unwrap_or(f64::MAX);
    let hair = 1e-7 * va;
    let fits = match how {
        'c' => m.value <= va + hair && m.value >= va - vt - hair,
        'f' => m.value >= va.max(vt) - hair && m.value <= va + vt + hair,
        _ => m.value <= va.min(vt) + hair,
    };
    if m.value <= 0.0 || m.error > 1e-6 * m.value || !fits {
        return Err(bad(format!("the result does not check: its volume would be {:.3} mm3", m.value)));
    }
    Ok(m.value)
}

// ---------------------------------------------------------------- the hole of a fastener through any wall

/// cuts the round hole of a fastener in the general way: through round, twisted and free-form walls, over edges and other
/// holes. The new body and how many walls the shank went through (0: it does not reach the body). A chamfer on the edges
/// of the hole is left out here, as on slanted faces
pub(crate) fn drilled_any(body: &Body, o: V3, dir: V3, d: &Drill, quality: [f64; 2]) -> Result<(Body, usize), Stop> {
    let bad = |text: &str| Stop { refusal: Refusal::Unsupported, text: text.to_string() };
    // (only the older mesh knows twisted walls)
    let mesh = match twisted(body) {
        true => body.mesh(quality[1].max(0.02)),
        false => body.mesh_checked_rel(quality[1].max(0.02), kernel::MESH_REL).map_err(|_| bad("a face of the part cannot be meshed"))?,
    };
    let at = |t: f64| [0, 1, 2].map(|k| o[k] + dir[k] * t);
    let mut p = d.profile.clone();
    let (first, last) = (p[0], p[p.len() - 1]);
    // an end in the air or on a face goes on a hair; one in the material is where the hole ends
    let buried = [holds(&mesh, at(first[0] - 2.0 * HAIR)), holds(&mesh, at(last[0] + 2.0 * HAIR))];
    if !buried[0] {
        if p[0][1] == p[1][1] { p[0][0] -= HAIR } else { p.insert(0, [first[0] - HAIR, first[1]]) }
    }
    if !buried[1] {
        let n = p.len();
        if p[n - 1][1] == p[n - 2][1] { p[n - 1][0] += HAIR } else { p.push([last[0] + HAIR, last[1]]) }
    }
    let mut turned: Vec<[f64; 2]> = vec![[0.0, p[0][0]]];
    turned.extend(p.iter().filter(|q| q[1] > 1e-9).map(|q| [q[1], q[0]]));
    turned.push([0.0, p[p.len() - 1][0]]);
    turned.dedup();
    let seed = if dir[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let x = cross(seed, dir);
    let l = (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
    let x = x.map(|v| v / l);
    let tool = kernel::revolve(&turned).and_then(|b| b.placed(o, x, cross(dir, x), dir)).map_err(|_| bad("the shape of the hole cannot be made"))?;
    counted(0);
    let made = match kernel::combine_any(body, &tool, Combine::Cut) {
        Err(s) if s.refusal == Refusal::Empty => return Err(bad("nothing would be left of the part")),
        other => other?,
    };
    // the wall of the shank; its pieces come from this face of the tool
    let shank = tool.faces.iter().position(|f| matches!(f.surface, Surface::Cylinder { radius, .. } if (radius - last[1]).abs() < 1e-9));
    let own = made.faces.iter().filter(|s| matches!(s, Source::Tool(_))).count();
    if own == 0 {
        return Ok((body.clone(), 0));
    }
    if buried[0] && buried[1] && !made.edges.iter().any(|e| matches!(e, Source::Meet { .. })) {
        return Err(bad("the negative body of a fastener lies wholly inside this part: a closed hollow is not cut"));
    }
    proved(body, Some(&tool), 'c', &made.body)?;
    let walls = made.faces.iter().filter(|s| matches!((s, shank), (Source::Tool(k), Some(f)) if *k as usize == f)).count();
    Ok((made.body, walls.max(1)))
}

/// is the point inside the closed mesh: the solid angle of all triangles from there
fn holds(m: &kernel::Mesh, p: V3) -> bool {
    let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let sum: f64 = m.triangles.iter().map(|t| {
        let [a, b, c] = t.map(|i| { let q = m.points[i as usize]; [q[0] - p[0], q[1] - p[1], q[2] - p[2]] });
        let [la, lb, lc] = [a, b, c].map(|v| dot(v, v).sqrt());
        let det = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        2.0 * det.atan2(la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb)
    }).sum();
    sum.abs() > std::f64::consts::TAU
}

/// do two bodies share room: a corner of one lies in the other, or an edge of a triangle goes through a triangle of the
/// other. For the question whether a tool reaches a part at all. None: one of them cannot be meshed
pub(crate) fn meet(a: &Body, b: &Body) -> Option<bool> {
    let [ma, mb] = [a, b].map(|x| x.mesh_checked(0.05).ok());
    let (ma, mb) = (ma?, mb?);
    let reach = |m: &kernel::Mesh| m.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |r, p| ([0, 1, 2].map(|k| r.0[k].min(p[k])), [0, 1, 2].map(|k| r.1[k].max(p[k]))));
    let apart = |x: &(V3, V3), y: &(V3, V3)| (0..3).any(|k| x.0[k] > y.1[k] || y.0[k] > x.1[k]);
    let (ra, rb) = (reach(&ma), reach(&mb));
    if apart(&ra, &rb) {
        return Some(false);
    }
    if mb.points.first().is_some_and(|p| holds(&ma, *p)) || ma.points.first().is_some_and(|p| holds(&mb, *p)) {
        return Some(true);
    }
    let sub = |p: V3, q: V3| [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
    let six = |a: V3, b: V3, c: V3, d: V3| {
        let (u, v, w) = (sub(b, a), sub(c, a), sub(d, a));
        u[0] * (v[1] * w[2] - v[2] * w[1]) - u[1] * (v[0] * w[2] - v[2] * w[0]) + u[2] * (v[0] * w[1] - v[1] * w[0])
    };
    let near = |m: &kernel::Mesh, r: &(V3, V3)| -> Vec<[V3; 3]> {
        m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).filter(|t| !apart(&([0, 1, 2].map(|k| t[0][k].min(t[1][k]).min(t[2][k])), [0, 1, 2].map(|k| t[0][k].max(t[1][k]).max(t[2][k]))), r)).collect()
    };
    let (ta, tb) = (near(&ma, &rb), near(&mb, &ra));
    let through = |t: &[V3; 3], s: &[V3; 3]| (0..3).any(|k| {
        let (p, q) = (s[k], s[(k + 1) % 3]);
        (six(t[0], t[1], t[2], p) > 0.0) != (six(t[0], t[1], t[2], q) > 0.0) && {
            let d = [six(p, q, t[0], t[1]), six(p, q, t[1], t[2]), six(p, q, t[2], t[0])];
            d.iter().all(|x| *x > 0.0) || d.iter().all(|x| *x < 0.0)
        }
    });
    Some(ta.iter().any(|t| tb.iter().any(|s| through(t, s) || through(s, t))))
}

// ---------------------------------------------------------------- the export of a part with a cut that failed

impl Project {
    /// of the parts an export of this row (None: the whole project) would write: those with a cut, a fuse or a hole that
    /// could not be made, and why
    pub(crate) fn failed_cuts(&self, node: Option<usize>) -> Vec<(String, String)> {
        let part = |i: usize| matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Instance(_));
        let rows: Vec<usize> = match node {
            Some(n) if part(n) => vec![n],
            Some(n) => self.parts_in(n).into_iter().filter(|i| self.visible(*i)).collect(),
            None => (0..self.nodes.len()).filter(|i| part(*i) && self.visible(*i)).collect(),
        };
        let mut out: Vec<(String, String)> = vec![];
        for i in rows {
            let k = self.owner(i);
            let Kind::Part(d) = &self.nodes[k].kind else { continue };
            let Some(e) = d.drill_problem.as_ref().filter(|_| d.part.is_some()) else { continue };
            let name = self.nodes[k].name.clone();
            if !out.iter().any(|o| o.0 == name) {
                out.push((name, e.clone()));
            }
        }
        out
    }
}

impl App {
    /// may this row be written (None: the whole project)? A part with a cut that failed is a wrong part: it is
    /// written with a warning that names it (Ok holds the words), or refused when export.failed_cut is refuse and the line does not
    /// say `anyway`
    pub(crate) fn export_gate(&self, node: Option<usize>, anyway: bool) -> Result<Option<String>, String> {
        let failed = self.project.failed_cuts(node);
        if failed.is_empty() {
            return Ok(None);
        }
        let said = failed.iter().map(|(n, e)| format!("{n} is NOT cut as it should be: {e}")).collect::<Vec<_>>().join("; ");
        match anyway || self.set.s("export.failed_cut") != "refuse" {
            true => Ok(Some(said)),
            false => Err(format!("{said}. Nothing is written: repair it, or write it nevertheless with the word anyway at the end of the line (set export.failed_cut warn does it always)")),
        }
    }
}
