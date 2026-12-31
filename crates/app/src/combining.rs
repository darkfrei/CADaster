// Bodies combined with bodies, and the holes of fasteners: in which ORDER the ways of the kernel are tried, what is
// asked of a result before it is taken, and what the person is told.
//
//   1. the older way (kernel::combine, drill, bore, through_hole): fast, exact, for planes, cylinders and cones;
//   2. a hole with a rounded mouth (repeats.rs, cut_rounded);
//   3. two bodies that stand on each other with one whole face each (kernel::stacked): the halves of an arrow gear;
//   4. the general way (kernel::combine_any, cut_many): any walls, twisted and free-form ones too;
//   (0. before all of them, since 0.0.89: tools that cut are taken out in ONE pass, kernel::cut_all: several at once, or one where a body has
//       free-form walls or edges. What it leaves goes the ways 1 to 5, one after the other. Setting boolean.way)
//   5. bodies that touch (kernel::combine_touching): faces in faces, edges and corners in faces, flush walls. It says in words when
//      bodies touch only along a line, or are nearly but not quite flush;
//   6. bodies whose walls are tangent in a place and cross there all the same (kernel::combine_crossing): a body with its mirror image.
// The next one is asked only when the one before refused for a reason of geometry; where a tool comes near a free-form
// wall the general way is asked first. Every result is checked; the reason of
// the last refusal is what the person reads. The end of the file: which parts may not be exported, because a cut of theirs
// could not be made (setting export.failed_cut).
use crate::app::App;
use crate::model::Drill;
use crate::project::{Kind, Project};
use cadaster_kernel::{self as kernel, Body, Combine, Edge, Refusal, Source, Stop, Surface};
use cadaster_kernel::zero::{joined_again, joined_so_far, Joined};
use std::cell::{Cell, RefCell};

type V3 = [f64; 3];

thread_local! {
    /// the settings boolean.way (many tools in one pass) and boolean.proof (only what a cut made is proved), as the program whose
    /// commands run on this thread has them
    static AT_ONCE: Cell<bool> = const { Cell::new(true) };
    static NEAR: Cell<bool> = const { Cell::new(true) };
}

/// asked before every command (app.rs `run_quiet`)
pub(crate) fn follow_settings(set: &crate::settings::Settings) {
    AT_ONCE.set(set.s("boolean.way").trim() != "one");
    NEAR.set(set.s("boolean.proof").trim() != "whole");
}
/// how much of a cut is proved when it is made
pub(crate) fn proof() -> kernel::Proof {
    if NEAR.get() { kernel::Proof::Near } else { kernel::Proof::Whole }
}

/// so many tools of plain walls go in one pass; fewer of them one after the other, which is as fast there and gives plain edges
const AT_ONCE_FROM: usize = 4;

/// the body has free-form or twisted walls, or a free-form edge
pub(crate) fn bent(b: &Body) -> bool {
    free_form(b) || twisted(b) || b.edges.iter().any(|e| matches!(e, Edge::Spline { .. }))
}

/// are these tools (all cut) taken out in one pass? `any`: the body has walls already that the older ways know only partly
pub(crate) fn goes_at_once(a: &Body, tools: &[&Body], any: bool) -> bool {
    AT_ONCE.get() && (tools.len() >= AT_ONCE_FROM || any || bent(a) || tools.iter().any(|t| bent(t)))
}

/// `kernel::cut_all`, counted as one general boolean
pub(crate) fn at_once(a: &Body, tools: &[Body]) -> Result<kernel::CutAll, Stop> {
    counted(0);
    counted(2);
    crate::times::of("cut at once", || kernel::cut_all(a, tools, proof()))
}

/// the same for tools that are all joined to it (`kernel::fuse_all`), or for what it has in common with one: the body, the tools that are
/// left over, those that changed nothing
pub(crate) fn joined_at_once(a: &Body, tools: &[Body], how: char) -> Result<(Body, Vec<usize>, Vec<usize>), Stop> {
    counted(0);
    counted(2);
    crate::times::of("fuse or common at once", || match how {
        'f' => kernel::fuse_all(a, tools, proof()).map(|f| (f.body, f.left.iter().map(|l| l.0).collect(), f.idle)),
        _ => kernel::common_all(a, &tools[0], proof()).map(|b| (b, vec![], vec![])),
    })
}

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
#[allow(dead_code)] pub(crate) const MEETS: f64 = cadaster_kernel::numbers::DEFAULT.length.contact.model_meets;
/// a hole goes this far (mm) past a face it begins or ends on, so that no face lies on a face
#[allow(dead_code)] const HAIR: f64 = cadaster_kernel::numbers::DEFAULT.march.step.model_hair;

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
    let Ok(m) = a.mesh_checked(num!(mesh.chord.model_reaches_free_form)) else { return true };
    let boxed = |p: &mut dyn Iterator<Item = V3>| p.fold(([f64::MAX; 3], [f64::MIN; 3]), |r: (V3, V3), p| ([0, 1, 2].map(|k| r.0[k].min(p[k])), [0, 1, 2].map(|k| r.1[k].max(p[k]))));
    let tools: Vec<(V3, V3)> = kernel::separate(tool).iter().filter_map(|t| t.mesh_checked(num!(mesh.chord.model_reaches_free_form)).ok()).map(|t| boxed(&mut t.points.iter().copied())).collect();
    m.triangles.iter().zip(&m.face_of).filter(|(_, f)| matches!(a.faces[**f as usize].surface, Surface::Spline(_))).any(|(t, _)| {
        let b = boxed(&mut t.iter().map(|i| m.points[*i as usize]));
        tools.iter().any(|t| (0..3).all(|k| b.0[k] < t.1[k] + num!(length.margin.model_reaches_free_form) && t.0[k] < b.1[k] + num!(length.margin.model_reaches_free_form)))
    })
}

type Reach = (V3, V3);
/// the box round the triangles of a body. None: it cannot be meshed
pub(crate) fn boxed(b: &Body) -> Option<Reach> {
    let m = b.mesh_checked(num!(mesh.chord.model_reaches_free_form)).ok()?;
    Some(m.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |r, p| ([0, 1, 2].map(|k| r.0[k].min(p[k])), [0, 1, 2].map(|k| r.1[k].max(p[k])))))
}
/// do these boxes say that the two bodies stand clear of each other
pub(crate) fn clear(a: &Option<Reach>, b: &Option<Reach>) -> bool {
    let room = num!(length.margin.model_reaches_free_form);
    matches!((a, b), (Some(a), Some(b)) if (0..3).any(|k| a.1[k] + room < b.0[k] || b.1[k] + room < a.0[k]))
}

/// bodies that touch or go through each other made one, the others left as they are: so few bodies as they hang together in
pub(crate) fn clusters(bodies: Vec<Body>) -> Vec<Body> {
    let mut out: Vec<(Body, Option<Reach>)> = vec![];
    for b in bodies {
        let reach = boxed(&b);
        let mut one = (b, reach);
        // (it may join two that did not touch until now: those are looked at again)
        let mut k = 0;
        while k < out.len() {
            let joined = (!clear(&out[k].1, &one.1)).then(|| crate::once::combined_once(&out[k].0, &one.0, 'f', true, [0.0, num!(mesh.chord.model_next_body)], true).ok()).flatten();
            match joined {
                Some((made, _)) => {
                    out.remove(k);
                    let reach = boxed(&made);
                    (one, k) = ((made, reach), 0);
                }
                None => k += 1,
            }
        }
        out.push(one);
    }
    out.into_iter().map(|x| x.0).collect()
}

/// tools that are joined to `a` and could not be, one after the other: those that lie flush with each other are made one first (a half
/// element and its mirror image, whose common face would end in the wall of the part), then all are joined. None: that does not go either
pub(crate) fn joined_in_clusters(a: &Body, tools: &[&Body]) -> Option<Body> {
    let all = clusters(tools.iter().map(|t| (*t).clone()).collect());
    if all.len() == tools.len() {
        return None;
    }
    let made = crate::once::cut_once(a, &all, 'f');
    let mut body = (*made.made).clone();
    for &k in &made.left {
        body = crate::once::combined_once(&body, &all[k], 'f', true, [0.0, num!(mesh.chord.model_next_body)], true).ok()?.0;
    }
    Some(body)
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
    a == b || a.faces.len() == b.faces.len() && matches!((of(a), of(b)), (Ok(v), Ok(w)) if (v - w).abs() <= num!(relative.result_check.model_tilted_step) * v.abs())
}

/// what the steps of a part did while its body was made: those that changed nothing (the step, and why in words) and those
/// whose outline touches the edge of the face it lies on or reaches over it
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Notes {
    pub idle: Vec<(usize, String)>,
    pub over: Vec<usize>,
    /// a step was made with the general way of the kernel: the older measure and mesh do not know its faces
    pub met: bool,
    /// pulls whose sides meet in a ridge or a point: the step, and the height where
    pub closed: Vec<(usize, f64)>,
    /// round corners that took the lean of the side beside them: the step, the name of the corner, the lean in degrees
    pub followed: Vec<(usize, String, f64)>,
    /// round corners between two sides that lean: the step, the name of the corner, whether it leans with them (a cone) or stands
    pub corners: Vec<(usize, String, bool)>,
    /// how the bodies that others gave it went. Not kept in a file: it is asked right after the line that brought them
    pub tried: Tried,
}

/// the tools of a part by their numbers in the list: those that could not be cut, joined or crossed, and those of a fuse that added nothing
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Tried {
    pub left: Vec<usize>,
    pub nothing: Vec<usize>,
}

impl Notes {
    /// compares the body before and after one outline of a pull, and keeps it when nothing was done
    pub(crate) fn look(&mut self, step: usize, outline: &crate::model::Outline, cut: bool, was: &Body, now: &Body) {
        if !same_size(was, now) {
            return;
        }
        let p = crate::stepin::polygon(outline);
        let mid = [0, 1].map(|k| (p.iter().map(|q| q[k]).fold(f64::MAX, f64::min) + p.iter().map(|q| q[k]).fold(f64::MIN, f64::max)) / 2.0);
        let at = format!("the outline around {} {} of the sketch", crate::doc::short(mid[0]), crate::doc::short(mid[1]));
        self.idle.push((step, match cut {
            true => format!("the cut takes nothing away: {at} lies beside the material (or where an outline before it has cut already)"),
            false => format!("the pull adds nothing: there is material already where {at} would add it"),
        }));
    }
}

/// `idle_now`, and when several outlines of that step do nothing every one of them is named
pub(crate) fn idle_now_all(was: Option<&crate::model::Part>, now: Option<&crate::model::Part>, edge: bool) -> Result<(), String> {
    idle_now(was, now, edge).map_err(|refusal| {
        let Some(p) = now else { return refusal };
        // (the middle of the outline, "100 10", stands between these words)
        let at = |why: &str| why.split_once("the outline around ").and_then(|x| x.1.split_once(" of the sketch")).map(|x| x.0.to_string());
        let Some(first) = p.notes.idle.iter().find(|i| refusal.contains(&i.1)) else { return refusal };
        let others: Vec<String> = p.notes.idle.iter().filter(|i| i.0 == first.0 && i.1 != first.1).filter_map(|i| at(&i.1)).collect();
        match others.is_empty() {
            true => refusal,
            false => format!("{refusal}. The same holds for the outlines around {}: take all of them out of the sketch or move them onto the material, then the line is taken", others.join(" and around ")),
        }
    })
}

/// a step that was pulled or changed now and does not do what its words say (the reason in words). `was`: the part before the
/// line. A step of an older file that never did anything is no news. `edge`: outlines over the edge of a face are taken
pub(crate) fn idle_now(was: Option<&crate::model::Part>, now: Option<&crate::model::Part>, edge: bool) -> Result<(), String> {
    let Some(p) = now else { return Ok(()) };
    let old = was.map(|w| &w.notes);
    if let Some((k, why)) = p.notes.idle.iter().find(|i| old.is_none_or(|o| !o.idle.iter().any(|j| j.0 == i.0))) {
        return Err(format!("refused: {why} (step {} of the part). Nothing is changed", k + 1));
    }
    match p.notes.over.iter().find(|k| old.is_none_or(|o| !o.over.contains(k))) {
        Some(k) if !edge => Err(format!("refused: the outline touches an edge of the face or reaches over it (step {} of the part). Nothing is changed; set sketch.over_edge cut takes what lies in the material", k + 1)),
        _ => Ok(()),
    }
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
        match remembered(a, tool, how, false) {
            Ok(b) => return Ok((b, true)),
            Err(s) if !matches!(s.refusal, Refusal::Touching | Refusal::Unsupported) => return Err(refused(s.refusal, Some(&s.text), a, tool)),
            Err(s) => general_said = Some(refused(s.refusal, Some(&s.text), a, tool)),
        }
    }
    counted(1);
    let first = match crate::times::of("older way", || kernel::combine(a, tool, op)) {
        Ok(b) => {
            let fine = if checked || free {
                crate::times::of("combined_well", || if proof() == kernel::Proof::Near { crate::stepin::combined_near(a, tool, how, &b) } else { crate::stepin::combined_well(a, tool, how, &b, quality) })
            } else if twisted(a) || twisted(tool) {
                crate::times::of("sound", || crate::stepin::sound(a, &b, None))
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
            match (how == 'c' && !checked).then(|| crate::project::cut_rounded(a, tool, num!(iterate.residual.fillet_general_tolerance))).flatten() {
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
    match remembered(a, tool, how, true) {
        Ok(b) => Ok((b, true)),
        // the words of a hole with a rounded mouth say more than those of the general way
        Err(s) if first.contains("mouth") => Err(format!("{first} ({})", s.text)),
        Err(s) => Err(refused(s.refusal, Some(&s.text), a, tool)),
    }
}

/// two bodies that stand a hair apart look as if they touched: how far it is, and what the model takes as nothing
fn hair_apart(a: &Body, tool: &Body) -> String {
    match kernel::apart(kernel::Thing::Body(a), kernel::Thing::Body(tool)) {
        Ok(d) if d.far > 0.0 && d.far < num!(length.contact.boolean) => format!(": the bodies stand {}{:.1e} mm apart, more than the precision of zero of the model ({} mm)", if [a, tool].iter().all(|b| b.faces.iter().all(|f| matches!(f.surface, Surface::Plane { .. }))) { "" } else { "at most " }, d.far, crate::built_with::mm(num!(length.contact.boolean_close))),
        _ => String::new(),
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
        (Refusal::Pieces, _) => format!("the part would fall into separate pieces{}", hair_apart(a, tool)),
        (Refusal::Touching, None) => String::from("the bodies only touch, or meet too closely to decide: move one a little"),
        (Refusal::Touching, Some(t)) => format!("the bodies only touch, or meet too closely to decide ({t}): move one a little"),
        (Refusal::Unsupported, None) => String::from("the two bodies cannot be combined in this position yet"),
        (Refusal::Unsupported, Some(t)) => format!("the two bodies cannot be combined in this position yet: {t}"),
        // (these words are whole sentences)
        (Refusal::LineContact | Refusal::NearlySame, Some(t)) => t.to_string(),
        (_, None) => String::from("the kernel refused to combine the bodies"),
        (_, Some(t)) => format!("the kernel refused to combine the bodies: {t}"),
    };
    format!("{words}{round}")
}

/// the question, the answer, the numbers it was found with (numbers_file.rs `table_now`), and what it joined below the precision of zero
type Asked = (char, Body, Body, Result<Body, Stop>, usize, Joined);
thread_local! {
    /// the last answers of the general way: it takes a second where the older one takes a millisecond, and a part is made
    /// again (for an export, an undo, a change beside it) with the same bodies
    static ANSWERS: RefCell<Vec<Asked>> = const { RefCell::new(vec![]) };
}
const REMEMBERED: usize = 32;

// `refused`: the older way was asked before and refused
fn remembered(a: &Body, tool: &Body, how: char, refused: bool) -> Result<Body, Stop> {
    let table = crate::numbers_file::table_now();
    let known = ANSWERS.with(|m| m.borrow().iter().find(|x| x.0 == how && x.4 == table && x.1 == *a && x.2 == *tool).map(|x| (x.3.clone(), x.5)));
    if let Some((made, joined)) = known {
        joined_again(joined);
        return made;
    }
    {
        let (made, joined) = joining(|| crate::times::of("general", || in_general(a, tool, how, refused)));
        ANSWERS.with(|m| {
            let mut m = m.borrow_mut();
            if m.len() >= REMEMBERED {
                let _ = m.remove(0);
            }
            m.push((how, a.clone(), tool.clone(), made.clone(), table, joined));
        });
        made
    }
}

/// `work`, and what the kernel joined below the precision of zero in it. It stays in the list of the thread as well
pub(crate) fn joining<T>(work: impl FnOnce() -> T) -> (T, Joined) {
    let before = joined_so_far();
    let made = work();
    let joined = joined_so_far();
    joined_again(before.and(joined));
    (made, joined)
}

/// the way 5 for what the general way refused with `said`: each tool by itself. Where it does not know better, `said` stays
#[allow(dead_code)] // (the callers went to touching_or_crossing)
pub(crate) fn touching(a: &Body, tools: &[Body], op: Combine, said: Stop) -> Result<Body, Stop> {
    if !matches!(said.refusal, Refusal::Touching | Refusal::Unsupported) {
        return Err(said);
    }
    let mut now = a.clone();
    for t in tools {
        now = match kernel::combine_touching(&now, t, op) {
            Ok(c) => c.body,
            Err(s) if matches!(s.refusal, Refusal::Touching | Refusal::Unsupported) => return Err(said),
            Err(s) => return Err(s),
        };
    }
    Ok(now)
}

/// the ways 5 and 6 for what the general way refused with `said`: as `touching`, and a tool whose walls are tangent to those of the part
/// in a place and cross them there (a body with its mirror image) goes to `kernel::combine_crossing`
pub(crate) fn touching_or_crossing(a: &Body, tools: &[Body], op: Combine, said: Stop) -> Result<Body, Stop> {
    if !matches!(said.refusal, Refusal::Touching | Refusal::Unsupported) {
        return Err(said);
    }
    let unsure = |s: &Stop| matches!(s.refusal, Refusal::Touching | Refusal::Unsupported);
    let mut now = a.clone();
    for t in tools {
        let made = match kernel::combine_touching(&now, t, op) {
            // (the way that came farthest knows what stands in the way; the general one says only that the bodies touch somewhere)
            Err(s) if unsure(&s) => kernel::combine_crossing(&now, t, op).map_err(|c| if unsure(&c) && c.text.starts_with("no two walls") { s } else { c }),
            other => other,
        };
        now = match made {
            Ok(c) => c.body,
            Err(s) if unsure(&s) && tools.len() > 1 => return Err(said),
            Err(s) => return Err(s),
        };
    }
    Ok(now)
}

/// The union of two spirals of one section (addons/vase/two.rs). Such walls are always tangent somewhere and cross there, so the way 6 is asked at once
/// and not after the others, which look at the same walls three times to say no. `halt`: told to stop, then None
pub(crate) fn united_spirals(a: &Body, b: &Body, halt: &dyn Fn() -> bool) -> Option<Result<Body, String>> {
    let (made, joined) = joining(|| kernel::combine_crossing_unless(a, b, Combine::Fuse, halt));
    Some(match made?.map(|c| c.body) {
        Err(s) => Err(refused(s.refusal, Some(&s.text), a, b)),
        Ok(body) => proved_with(a, Some(b), 'f', &body, joined).map(|_| body).map_err(|s| refused(s.refusal, Some(&s.text), a, b)),
    })
}

// the ways 3 to 6, and the check of what they made
fn in_general(a: &Body, tool: &Body, how: char, refused: bool) -> Result<Body, Stop> {
    counted(0);
    // (its answer is not asked for a second time)
    let any = if refused { kernel::combine_any_after } else { kernel::combine_any };
    let (made, joined) = joining(|| match how {
        'c' => {
            let tools = kernel::separate(tool);
            if tools.len() > 1 { kernel::cut_many(a, &tools) } else { any(a, tool, Combine::Cut) }.map(|c| c.body).or_else(|s| touching_or_crossing(a, &tools, Combine::Cut, s))
        }
        'f' => kernel::stacked_apart(a, tool).or_else(|_| any(a, tool, Combine::Fuse).map(|c| c.body)).or_else(|s| touching_or_crossing(a, std::slice::from_ref(tool), Combine::Fuse, s)),
        _ => any(a, tool, Combine::Common).map(|c| c.body).or_else(|s| touching_or_crossing(a, std::slice::from_ref(tool), Combine::Common, s)),
    });
    let made = made?;
    proved_with(a, Some(tool), how, &made, joined)?;
    Ok(made)
}

/// the kernel's own check of a body the general way made, and a volume that the two bodies allow
fn proved(a: &Body, tool: Option<&Body>, how: char, made: &Body) -> Result<f64, Stop> {
    proved_with(a, tool, how, made, Joined::default())
}

/// the same; what was joined below the precision of zero leaves a layer of that thickness between the bodies or takes one away
fn proved_with(a: &Body, tool: Option<&Body>, how: char, made: &Body, joined: Joined) -> Result<f64, Stop> {
    counted(2);
    let bad = |text: String| Stop { refusal: Refusal::Unsupported, text };
    made.check().map_err(|_| bad(String::from("the faces of the result do not close")))?;
    let m = made.volume_measured().map_err(|_| bad(String::from("the result cannot be measured")))?;
    let of = |b: &Body| b.volume_measured().map(|m| m.value).map_err(|_| bad(String::from("a body cannot be measured")));
    let va = of(a)?;
    let vt = tool.map(of).transpose()?.unwrap_or(f64::MAX);
    let hair = num!(relative.result_check.model_proved_2) * va + tool.map_or(0.0, |t| joined.layer(a, t));
    let fits = match how {
        'c' => m.value <= va + hair && m.value >= va - vt - hair,
        'f' => m.value >= va.max(vt) - hair && m.value <= va + vt + hair,
        _ => m.value <= va.min(vt) + hair,
    };
    if m.value <= 0.0 || m.error > num!(relative.result_check.model_proved) * m.value || !fits {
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
        true => body.mesh(quality[1].max(num!(mesh.chord.model_drilled_any))),
        false => body.mesh_checked_rel(quality[1].max(num!(mesh.chord.model_drilled_any)), num!(mesh.heuristic.mesh_mesh_rel)).map_err(|_| bad("a face of the part cannot be meshed"))?,
    };
    let at = |t: f64| [0, 1, 2].map(|k| o[k] + dir[k] * t);
    let mut p = d.profile.clone();
    let (first, last) = (p[0], p[p.len() - 1]);
    // an end in the air or on a face goes on a hair; one in the material is where the hole ends
    let buried = [holds(&mesh, at(first[0] - num!(relative.factor_on_tolerance.model_drilled_any) * num!(march.step.model_hair))), holds(&mesh, at(last[0] + num!(relative.factor_on_tolerance.model_drilled_any) * num!(march.step.model_hair)))];
    if !buried[0] {
        if p[0][1] == p[1][1] { p[0][0] -= num!(march.step.model_hair) } else { p.insert(0, [first[0] - num!(march.step.model_hair), first[1]]) }
    }
    if !buried[1] {
        let n = p.len();
        if p[n - 1][1] == p[n - 2][1] { p[n - 1][0] += num!(march.step.model_hair) } else { p.push([last[0] + num!(march.step.model_hair), last[1]]) }
    }
    let mut turned: Vec<[f64; 2]> = vec![[0.0, p[0][0]]];
    turned.extend(p.iter().filter(|q| q[1] > num!(length.lies_on.sheet_app)).map(|q| [q[1], q[0]]));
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
    let shank = tool.faces.iter().position(|f| matches!(f.surface, Surface::Cylinder { radius, .. } if (radius - last[1]).abs() < num!(length.same_geometry.solids)));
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
    let [ma, mb] = [a, b].map(|x| x.mesh_checked(num!(mesh.chord.model_reaches_free_form)).ok());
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

impl Kind {
    /// the part of a row that is one
    pub(crate) fn part(&self) -> Option<&crate::doc::Doc> {
        match self {
            Kind::Part(d) => Some(d),
            _ => None,
        }
    }
}

impl Project {
    /// the rows that only take material away and are nothing to make: negative bodies, and the tools of `cut` that carry no sign
    /// of a part (no material, no library part, not opened from a STEP file or made whole by an add-on, not cut, joined or drilled by another body). With them the members of an array
    /// of such a body
    pub(crate) fn tool_rows(&self) -> Vec<usize> {
        let negatives = self.negatives();
        let cutting = |i: usize| match &self.nodes[self.owner(i)].kind {
            Kind::Part(d) => self.words_of(self.owner(i)).material.is_none() && !d.on_file() && !crate::addons::library::protected(d) && d.combined.is_empty() && d.part.as_ref().is_none_or(|p| p.holes == 0),
            _ => false,
        };
        // (with the members that repeat them, in arrays of arrays too)
        let cuts: Vec<usize> = self.nodes.iter().enumerate().filter_map(|(p, n)| Some((p, n.kind.part()?))).flat_map(|(p, d)| d.combined.iter().filter(|c| c.0 == 'c').filter_map(|c| self.at_label(&c.1)).filter(|i| cutting(*i)).flat_map(|i| self.twins(i, p)).collect::<Vec<_>>()).collect();
        (0..self.nodes.len()).filter(|&i| matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Instance(_)) && !self.is_sketch(i)).filter(|&i| negatives.contains(&self.owner(i)) || cuts.contains(&i)).collect()
    }

    /// did the line do what its words say to the part? Not asked while the lines of a file are run again: what an older
    /// version took stays
    pub(crate) fn did_it(&self, was: Option<&crate::doc::Doc>, now: &crate::doc::Doc) -> Result<(), String> {
        match self.replaying {
            true => Ok(()),
            false => idle_now_all(was.and_then(|d| d.part.as_ref()), now.part.as_ref(), self.over_edge),
        }
    }

    /// a line for the active part; a step that does nothing afterwards is refused and the part stays as it was
    pub(crate) fn change_part(&mut self, cmd: &str) -> Result<String, String> {
        let was = (!self.replaying).then(|| self.part_doc().clone());
        let said = self.part_doc_mut().run(cmd)?;
        if let Some(was) = was {
            if let Err(e) = self.did_it(Some(&was), self.part_doc()) {
                *self.part_doc_mut() = was;
                return Err(e);
            }
        }
        Ok(said)
    }

    /// of the parts an export of this row (None: the whole project) would write: those with a cut, a fuse or a hole that
    /// could not be made, and why
    pub(crate) fn failed_cuts(&self, node: Option<usize>, without: &[usize]) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = vec![];
        for i in self.written_rows(node, without) {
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

    /// what an export leaves out (`tools`), for an export of this row: nothing when the row holds tools only. Who names such a row wants them
    pub(crate) fn left_beside(&self, node: Option<usize>, tools: Vec<usize>) -> Vec<usize> {
        match node {
            Some(n) if self.bodies_in(n).iter().all(|r| tools.contains(r)) => vec![],
            _ => tools,
        }
    }

    /// is this the row that the array `top`, which is exported by its name, repeats: a fuse by the name of that row has hidden it alone
    pub(crate) fn first_of(&self, top: usize, i: usize) -> bool {
        self.source_of(i) == Some(top)
    }

    /// the bodies that an export of an assembly or an array writes: those that are not hidden in it (it may be out of sight itself)
    pub(crate) fn written_in(&self, top: usize, tools: &[usize]) -> Vec<usize> {
        let shown = |mut i: usize| loop {
            match self.nodes[i].parent {
                _ if i == top => return true,
                Some(p) if self.nodes[i].shown || self.first_of(top, i) => i = p,
                _ => return false,
            }
        };
        let without = self.left_beside(Some(top), tools.to_vec());
        self.bodies_in(top).into_iter().filter(|&i| shown(i) && !without.contains(&i)).collect()
    }

    /// the rows that an export of this row (None: the whole project) writes
    pub(crate) fn written_rows(&self, node: Option<usize>, without: &[usize]) -> Vec<usize> {
        let part = |i: usize| matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Instance(_) | Kind::Sharer(_));
        match node {
            Some(n) if part(n) => vec![n],
            Some(n) => self.written_in(n, without),
            None => (0..self.nodes.len()).filter(|i| part(*i) && self.visible(*i) && !without.contains(i)).collect(),
        }
    }

    /// of these parts the ones that were cut by others in the general way: after each cut only what it made was proved (setting
    /// boolean.proof), so the whole body is proved before a file of it is written, once for every state of it. The name and what is wrong
    pub(crate) fn unproved(&self, node: Option<usize>, without: &[usize]) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = vec![];
        let mut seen = vec![];
        for i in self.written_rows(node, without) {
            let k = self.owner(i);
            let Kind::Part(d) = &self.nodes[k].kind else { continue };
            let Some(p) = crate::behind::wants_proof(d) else { continue };
            if seen.contains(&k) {
                continue;
            }
            seen.push(k);
            let said = crate::behind::proved(&p.solid).map(|u| crate::behind::words(&u, p));
            out.extend(said.map(|e| (self.nodes[k].name.clone(), e)));
        }
        out
    }
}

impl App {
    /// the rows that an export of the whole project or of an assembly leaves out (setting export.tools)
    pub(crate) fn not_exported(&self) -> Vec<usize> {
        if self.set.s("export.tools") == "on" { vec![] } else { self.project.tool_rows() }
    }

    /// the words about the shown bodies that this export leaves out; None: a part alone, or nothing is left out
    pub(crate) fn left_out(&self, node: Option<usize>) -> Option<String> {
        let within = |mut i: usize| loop {
            match (node, self.project.nodes[i].parent) {
                (None, _) => return true,
                (Some(n), Some(p)) if p == n => return true,
                (_, Some(p)) => i = p,
                _ => return false,
            }
        };
        if node.is_some_and(|n| matches!(self.project.nodes[n].kind, Kind::Part(_) | Kind::Instance(_))) {
            return None;
        }
        let names: Vec<String> = self.project.left_beside(node, self.not_exported()).into_iter().filter(|&i| self.project.visible(i) && within(i)).map(|i| self.project.name_of(i)).collect();
        let more = if names.len() > 6 { format!(" and {} more", names.len() - 6) } else { String::new() };
        (!names.is_empty()).then(|| format!("left out, because they only take material away: {}{more} (set export.tools on writes them too; step file ... row <name> writes one)", names.iter().take(6).cloned().collect::<Vec<_>>().join(", ")))
    }

    /// may this row be written (None: the whole project)? A part with a cut that failed is a wrong part: it is
    /// written with a warning that names it (Ok holds the words), or refused when export.failed_cut is refuse and the line does not
    /// say `anyway`
    pub(crate) fn export_gate(&mut self, node: Option<usize>, anyway: bool) -> Result<Option<String>, String> {
        crate::behind::settle(self);
        let wrong = self.project.unproved(node, &self.not_exported());
        if let (false, Some((n, e))) = (anyway, wrong.first()) {
            return Err(format!("{n} is not sound: {e}. Nothing is written: set boolean.proof whole and set boolean.way one, and make the part again (undo, redo); the word anyway at the end of the line writes it nevertheless"));
        }
        let failed = self.project.failed_cuts(node, &self.not_exported());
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
