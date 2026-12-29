// A HOLE BY NUMBERS (`negative hole ..`): what it IS, and how it stays what it was made as.
//
//   THE ROW        a part of its own: a body of revolution with the shape of the hole, hidden, taken away from the part it was made in
//                  (Doc::combined with the letter n). It is moved, repeated and deleted like any other row
//   THE NUMBERS    `Bore` (Doc::bore of that row): diameter, depth or THROUGH, mouth, bottom, the middle of the mouth and the way out. The
//                  body is made of them, and `negative change row "Hole D6.1" diameter 7` makes it anew. The person who changes the body
//                  itself (a pull, a revolve on that row) has an ordinary body afterwards, and is told
//   THROUGH        is no length. The part hands the body it has BEFORE its tools (`grown`): where that reaches farther than the hole, the hole
//                  is made longer, and where the skin of the part has grown over the mouth, the mouth goes out to it. So a step that makes the
//                  part thicker, a moved face, material that is added, another part under the same hole and an applied cut all keep it open.
//                  A hole that is long enough stays number for number as it was made
//   THE MOUTH      in the part it was made in a countersink, a counterbore, a rounded or chamfered mouth stays on its face, whichever way it moves
use super::repeats::{after, inverse, number, on, point, unit, Was};
use super::*;
use crate::doc::short;
use crate::pairs::{self, Form, Norm, Out, Pairs, REST};
use cadaster_kernel::{space, Body, Mesh};
use std::collections::HashMap;

type V3 = [f64; 3];

/// so far a hole goes on over its mouth, and a hole right through behind the part (mm)
const OVER: f64 = 1.0;

/// how a hole begins
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mouth {
    Plain,
    Fillet(f64),
    Chamfer(f64),
    /// diameter, whole angle
    Sink(f64, f64),
    /// diameter, depth
    Step(f64, f64),
}

/// a hole as its numbers
#[derive(Clone, Debug, PartialEq)]
pub struct Bore {
    /// the middle of the mouth; V is the way out of the hole, U and N lie across
    pub frame: Frame,
    pub diameter: f64,
    /// so deep the body is (right through: what was enough for the part as it was then)
    pub depth: f64,
    pub through: bool,
    pub mouth: Mouth,
    /// the whole angle of the tip of the drill in degrees; 0: a flat bottom
    pub tip: f64,
    /// where the skin of the part lay when it was made, over (above 0) or under the mouth
    pub gap: f64,
    /// the part it was made in
    pub of: String,
    /// this list of tools is that of the part it was made in
    pub home: bool,
}

inner_enum!(Mouth { 0 Plain, 1 Fillet(r), 2 Chamfer(s), 3 Sink(d, a), 4 Step(d, h) });
inner_fields!(Bore { frame, diameter, depth, through, mouth, tip, gap, of, home });

/// the bodies of others that change a part, and beside each the holes it is made of (none: another kind of body)
#[derive(Clone, Copy, Default)]
pub struct Tools<'a> {
    pub list: &'a [crate::model::Tool],
    pub bores: &'a [Vec<Bore>],
}

impl std::ops::Deref for Tools<'_> {
    type Target = [crate::model::Tool];

    fn deref(&self) -> &Self::Target {
        self.list
    }
}

impl<'a> From<&'a [crate::model::Tool]> for Tools<'a> {
    fn from(list: &'a [crate::model::Tool]) -> Self {
        Tools { list, bores: &[] }
    }
}

impl Tools<'_> {
    /// the bodies that stand for the tools whose holes do not reach through this body any more (by the number of the tool)
    pub(crate) fn grown(&self, bare: &Body) -> std::collections::HashMap<usize, Vec<Body>> {
        let mut out = std::collections::HashMap::new();
        if !self.bores.iter().flatten().any(|b| b.through) {
            return out;
        }
        let Some(first) = Skin::of(bare) else { return out };
        let mut skins = vec![first];
        for (k, bores) in self.bores.iter().enumerate().take(self.list.len()) {
            // (what is joined to the part before the hole is a part of it)
            if self.list[k].0 == 'f' {
                skins.extend(Skin::of(&self.list[k].1));
            }
            let new: Vec<Option<Bore>> = bores.iter().map(|b| b.grown(&skins)).collect();
            if new.iter().all(Option::is_none) {
                continue;
            }
            let bodies: Result<Vec<Body>, String> = bores.iter().zip(new).map(|(b, n)| n.as_ref().unwrap_or(b).body()).collect();
            if let Ok(b) = bodies {
                out.insert(k, b);
            }
        }
        out
    }
}

/// a body as triangles, to see how far it reaches, and which of them lie in flat faces: those are where the face is, the others near it
pub(crate) struct Skin {
    mesh: Mesh,
    flat: Vec<bool>,
}

impl Skin {
    pub(crate) fn of(b: &Body) -> Option<Skin> {
        let mesh = b.mesh_checked(num!(mesh.chord.model_reaches_free_form)).ok()?;
        let flat = mesh.face_of.iter().map(|f| b.faces.get(*f as usize).is_some_and(|f| matches!(f.surface, cadaster_kernel::Surface::Plane { .. }))).collect();
        Some(Skin { mesh, flat })
    }

    /// how far the body reaches along the normal of a plane, below and above it, over this box of the plane; behind a round face so much
    /// farther that no skin of it is left. `at`: the plane its own coordinates stand on
    pub(crate) fn reach(&self, at: &Frame, f: &Frame, (lo, hi): ([f64; 2], [f64; 2])) -> Option<(f64, f64)> {
        let q: Vec<V3> = self.mesh.points.iter().map(|p| {
            let d = space::sub(at.at(p[0], p[1], p[2]), f.o);
            [space::dot(d, f.u), space::dot(d, f.v), space::dot(d, f.n)]
        }).collect();
        let over = |t: &&[V3; 3]| (0..2).all(|k| t.iter().any(|p| p[k] >= lo[k]) && t.iter().any(|p| p[k] <= hi[k]));
        let all: Vec<([V3; 3], f64)> = self.mesh.triangles.iter().zip(&self.flat).map(|(t, flat)| (t.map(|i| q[i as usize]), if *flat { 0.0 } else { OVER })).filter(|t| over(&&t.0)).collect();
        let ends = |sign: f64| all.iter().map(|(t, more)| t.iter().map(|p| p[2] * sign).fold(f64::MIN, f64::max) + more).fold(f64::MIN, f64::max);
        (!all.is_empty()).then(|| (-ends(-1.0), ends(1.0)))
    }

}

/// how far the skin at the mouth of a hole lies from where it was when the hole was made; 0: as near as this can be told
fn stepped(skins: &[Skin], b: &Bore) -> f64 {
    let Some((out, flat)) = over(skins, &b.frame) else { return 0.0 };
    let sure = if flat { num!(mesh.chord.model_chord) } else { OVER / 2.0 };
    if (out - b.gap).abs() > sure { out - b.gap } else { 0.0 }
}

impl Bore {
    /// the outline that is turned: a line of a sketch through the axis, whose vertical line is the axis; zero is the mouth. Over the mouth
    /// the body goes on a little, so that it cuts through the face and does not end on it
    fn outline(&self) -> Result<String, String> {
        let (r, depth) = (self.diameter / 2.0, self.depth);
        let mouth = match self.mouth {
            Mouth::Plain => format!(" {r} {OVER}"),
            Mouth::Fillet(s) | Mouth::Chamfer(s) if !(s > 0.0 && s < depth) => {
                let w = if matches!(self.mouth, Mouth::Fillet(_)) { "fillet" } else { "chamfer" };
                return Err(format!("negative hole: mouth {w}: it is mouth fillet <mm> or mouth chamfer <mm>, above 0 and less than the depth"));
            }
            Mouth::Fillet(s) => format!(" {r} {} arc {} 0 around {} {} right points {} {OVER}", -s, r + s, r + s, -s, r + s),
            Mouth::Chamfer(s) => format!(" {r} {} {} 0 {} {OVER}", -s, r + s, r + s),
            Mouth::Sink(d, deg) => {
                let big = self.wide("countersink_diameter", d)?;
                if !(1.0..180.0).contains(&deg) {
                    return Err(String::from("negative hole: countersink_angle is the whole angle of the cone in degrees, 1 to below 180 (a countersunk screw: 90)"));
                }
                let s = (big - r) / (deg.to_radians() / 2.0).tan();
                if s >= depth {
                    return Err(format!("negative hole: the countersink would be {} mm deep and the hole is {} mm: a larger angle, a smaller diameter or a deeper hole", short((s * num!(output.rounding.model_edge_line)).round() / num!(output.rounding.model_edge_line)), short(depth)));
                }
                format!(" {r} {} {big} 0 {big} {OVER}", -s)
            }
            Mouth::Step(d, deep) => {
                let big = self.wide("counterbore_diameter", d)?;
                if !(deep > 0.0 && deep < depth) {
                    return Err(format!("negative hole: counterbore_depth is above 0 and less than the hole ({} mm)", short(depth)));
                }
                format!(" {r} {} {big} {} {big} {OVER}", -deep, -deep)
            }
        };
        let tip = if self.tip > 0.0 { r / (self.tip.to_radians() / 2.0).tan() } else { 0.0 };
        Ok(format!("poly points 0 {} {r} {}{mouth} 0 {OVER}", -depth - tip, -depth))
    }

    fn wide(&self, name: &str, d: f64) -> Result<f64, String> {
        match d > self.diameter {
            true => Ok(d / 2.0),
            false => Err(format!("negative hole: {name} is larger than the diameter of the hole ({} mm)", short(self.diameter))),
        }
    }

    /// the part that is this hole
    fn doc(&self, name: &str, height: f64, quality: [f64; 2]) -> Result<Doc, String> {
        let mut doc = Doc::new(name, self.frame, "a plane of its own");
        (doc.default_height, doc.quality) = (height, quality);
        doc.run(&self.outline()?)?;
        doc.run("revolve")?;
        doc.bore = Some(self.clone());
        Ok(doc)
    }

    /// the body alone, where the frame stands
    pub(crate) fn body(&self) -> Result<Body, String> {
        let d = self.doc("Hole", OVER, [0.0, num!(mesh.chord.model_next_body)])?;
        let p = d.part.as_ref().ok_or("the hole has no body")?;
        cadaster_kernel::placed_any(&p.solid, p.base.o, p.base.u, p.base.v, p.base.n).map_err(crate::model::why)
    }

    /// the same hole, seen from elsewhere: `way` takes a point of the old coordinates to the new ones
    pub(super) fn moved(&self, way: &Pose) -> Bore {
        let f = self.frame;
        Bore { frame: Frame { o: space::add(apply(&way.0, f.o), way.1), u: apply(&way.0, f.u), v: apply(&way.0, f.v), n: apply(&way.0, f.n) }, ..self.clone() }
    }

    /// its image in a plane (a point and the normal, length 1). A hole is round: nothing but its place changes
    pub(crate) fn mirrored(&self, at: V3, normal: V3) -> Bore {
        let turn = |v: V3| space::along(v, normal, -2.0 * space::dot(v, normal));
        let f = self.frame;
        let (u, v) = (turn(f.u), turn(f.v));
        Bore { frame: Frame { o: space::add(at, turn(space::sub(f.o, at))), u, v, n: space::cross(u, v) }, ..self.clone() }
    }

    /// this hole for a part that looks so: longer, or its mouth farther out; None: it is right as it is
    pub(crate) fn grown(&self, bare: &[Skin]) -> Option<Bore> {
        if !self.through {
            return None;
        }
        let far = bare.iter().map(|s| behind(&s.mesh.points, self.frame.o, self.frame.v)).fold(0.0, f64::max);
        let step = match self.mouth {
            // (a plain hole goes on over its mouth: only what is thicker than that closes it)
            Mouth::Plain => over(bare, &self.frame).map_or(0.0, |o| o.0).max(OVER / 2.0) - OVER / 2.0,
            _ => stepped(bare, self),
        };
        let step = match self.mouth {
            Mouth::Plain if step > 0.0 => step + OVER / 2.0,
            _ if step < 0.0 && !self.home => 0.0,
            _ => step,
        };
        let deep = if far + OVER / 2.0 > self.depth { beyond(far) } else { self.depth };
        (step != 0.0 || deep != self.depth).then(|| {
            let mut b = Bore { depth: deep + step, ..self.clone() };
            b.frame.o = space::along(b.frame.o, b.frame.v, step);
            b
        })
    }

    /// as a person reads it: "D7 through", "D5 12 deep, countersink D10 90 deg"
    pub(crate) fn words(&self) -> String {
        let mouth = match self.mouth {
            Mouth::Plain => String::new(),
            Mouth::Fillet(r) => format!(", mouth rounded {}", short(r)),
            Mouth::Chamfer(s) => format!(", mouth chamfered {}", short(s)),
            Mouth::Sink(d, a) => format!(", countersink D{} {} deg", short(d), short(a)),
            Mouth::Step(d, h) => format!(", counterbore D{} {} deep", short(d), short(h)),
        };
        let deep = if self.through { String::from("through") } else { format!("{} deep", short(self.depth)) };
        format!("D{} {deep}{mouth}{}", short(self.diameter), if self.tip > 0.0 { format!(", tip {} deg", short(self.tip)) } else { String::new() })
    }
}

/// how far a body reaches from a point against the way `v`
fn behind(points: &[V3], o: V3, v: V3) -> f64 {
    points.iter().map(|q| -space::dot(space::sub(*q, o), v)).fold(0.0, f64::max)
}

/// a length that ends behind the last point `far` away
fn beyond(far: f64) -> f64 {
    (far * num!(output.rounding.model_edge_line)).ceil() / num!(output.rounding.model_edge_line) + OVER
}

/// where the skin of a part lies on the axis of a hole, from its mouth along the way out: the end of the material the mouth is in, or the first
/// material under it; and whether that is a flat face. The part is all of these bodies together. None: the axis meets none
fn over(skins: &[Skin], f: &Frame) -> Option<(f64, bool)> {
    let hair = num!(march.step.model_hair);
    // (three lines a hair beside the axis: the axis itself often runs along the side of a triangle)
    let mut found: Vec<(f64, bool)> = [(1.0, 2.0), (-3.0, 1.0), (2.0, -3.0)].iter().filter_map(|(a, b)| {
        let o = space::along(space::along(f.o, f.u, a * hair), f.n, b * hair);
        // from where to where there is material, of each body by itself
        let mut runs: Vec<[(f64, bool); 2]> = skins.iter().flat_map(|s| {
            let mut at: Vec<(f64, bool)> = s.mesh.triangles.iter().zip(&s.flat).filter_map(|(t, flat)| Some((crossing(t.map(|i| s.mesh.points[i as usize]), o, f)?, *flat))).collect();
            at.sort_by(|a, b| a.0.total_cmp(&b.0));
            at.chunks_exact(2).map(|r| [r[0], r[1]]).collect::<Vec<_>>()
        }).collect();
        runs.sort_by(|a, b| a[0].0.total_cmp(&b[0].0));
        // (bodies that touch or overlap are one piece of material)
        let mut all: Vec<[(f64, bool); 2]> = vec![];
        for r in runs {
            match all.last_mut().filter(|l| r[0].0 <= l[1].0 + hair) {
                Some(l) if r[1].0 > l[1].0 => l[1] = r[1],
                Some(_) => {}
                None => all.push(r),
            }
        }
        let inside = all.iter().find(|r| r[0].0 < hair && r[1].0 > hair);
        inside.or_else(|| all.iter().rev().find(|r| r[1].0 <= hair)).map(|r| r[1])
    }).collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.get(found.len() / 2).copied()
}

// where the line through o along V goes through a triangle
fn crossing(t: [V3; 3], o: V3, f: &Frame) -> Option<f64> {
    let q = t.map(|p| { let d = space::sub(p, o); [space::dot(d, f.u), space::dot(d, f.n), space::dot(d, f.v)] });
    let side = |a: V3, b: V3| a[0] * b[1] - a[1] * b[0];
    let s = [side(q[1], q[2]), side(q[2], q[0]), side(q[0], q[1])];
    let all = s[0] + s[1] + s[2];
    (all != 0.0 && (s.iter().all(|x| *x >= 0.0) || s.iter().all(|x| *x <= 0.0))).then(|| (0..3).map(|k| s[k] * q[k][2]).sum::<f64>() / all)
}

// ---------------------------------------------------------------- the commands

/// the names that say what a hole looks like and where it is
pub(super) const SHAPE: [&str; 11] = ["diameter", "depth", "through", "countersink_diameter", "countersink_angle", "counterbore_diameter", "counterbore_depth", "mouth", "bottom", "at", "normal"];

/// what must go together in the words about the shape
pub(super) fn fits(f: &'static Form, p: &Pairs) -> Result<(), String> {
    if p.has("depth") && p.has("through") {
        return Err(pairs::refuse(f, "depth and through together: give one of them"));
    }
    if p.has("through") && p.has("bottom") && p.one("bottom") != Some("flat") {
        return Err(pairs::refuse(f, "a hole right through has no bottom"));
    }
    if let Some(v) = p.get("mouth") {
        let good = matches!(v.iter().map(String::as_str).collect::<Vec<_>>()[..], ["plain"] | ["fillet" | "chamfer", _]);
        if !good {
            return Err(pairs::refuse(f, "mouth is mouth fillet <mm>, mouth chamfer <mm> or mouth plain"));
        }
    }
    if [p.has("mouth"), p.has("countersink_diameter") || p.has("countersink_angle"), p.has("counterbore_diameter") || p.has("counterbore_depth")].iter().filter(|x| **x).count() > 1 {
        return Err(pairs::refuse(f, "mouth, countersink and counterbore: give one of them"));
    }
    Ok(())
}

/// `negative change row "Hole D6.1" diameter 7` as the log keeps it
pub(super) fn change_line(f: &'static Form, p: &Pairs, mut o: Out, c: &pairs::Ctx) -> Result<Norm, String> {
    if let Some(n) = ["of", "off", "hole"].iter().find(|n| p.has(n)) {
        return Err(pairs::refuse(f, &format!("{n} does not go with change: the hole stays in its part, and what is not named stays as it is")));
    }
    if !SHAPE.iter().any(|n| p.has(n)) {
        return Err(pairs::refuse(f, "change: say what: diameter, depth or through, a mouth, bottom, at, normal"));
    }
    fits(f, p)?;
    pairs::rows_sel(f, p, c, &mut o, false, true)?;
    let mut head = Out::new();
    head.put("change", vec![]);
    head.items.append(&mut o.items);
    head.defaults.append(&mut o.defaults);
    for (n, v) in p.items.iter().filter(|i| SHAPE.contains(&i.0)) {
        head.put(n, v.clone());
    }
    if let Some(v) = p.get("name") {
        head.put("name", vec![format!("\"{}\"", v.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" "))]);
        if p.has(pairs::EXACT) {
            head.put(pairs::EXACT, vec![]);
        }
    }
    let n = head.finish("negative", String::new());
    Ok(Norm { pos: n.canon.clone(), ..n })
}

/// the words of FORM_NEGATIVE that only a change has
pub(super) const CHANGE: (&str, usize) = ("change", 0);
pub(super) const MOUTH: (&str, usize) = ("mouth", REST);

impl Bore {
    /// takes what the line says of the shape; what it does not say stays
    fn read(&mut self, p: &Pairs) -> Result<(), String> {
        let above = |name: &str| number(p, name).map(|v| if v > 0.0 { Ok(v) } else { Err(format!("negative hole: {name} is a length in mm above 0")) }).transpose();
        self.diameter = above("diameter")?.unwrap_or(self.diameter);
        if let Some(d) = above("depth")? {
            (self.depth, self.through) = (d, false);
        }
        if p.has("through") {
            (self.through, self.tip) = (true, 0.0);
        }
        self.mouth = match p.get("mouth").map(|v| (v[0].as_str(), v.get(1).map_or(0.0, |s| pairs::value(s)))) {
            Some(("fillet", r)) => Mouth::Fillet(r),
            Some(("chamfer", s)) => Mouth::Chamfer(s),
            Some(_) => Mouth::Plain,
            None => self.mouth,
        };
        // (of a mouth that is there already one of the two numbers may be left out)
        for (a, b, step) in [("countersink_diameter", "countersink_angle", false), ("counterbore_diameter", "counterbore_depth", true)] {
            if !p.has(a) && !p.has(b) {
                continue;
            }
            let had = match (self.mouth, step) {
                (Mouth::Sink(d, x), false) | (Mouth::Step(d, x), true) => Some((d, x)),
                _ => None,
            };
            let one = |name: &str, was: Option<f64>| number(p, name).or(was).ok_or(format!("negative hole: {name} is missing: {a} and {b} go together"));
            let (d, x) = (one(a, had.map(|h| h.0))?, one(b, had.map(|h| h.1))?);
            self.mouth = if step { Mouth::Step(d, x) } else { Mouth::Sink(d, x) };
        }
        if let Some(v) = p.get("bottom") {
            self.tip = match v.iter().map(String::as_str).collect::<Vec<_>>()[..] {
                ["flat"] => 0.0,
                ["cone", deg] if (1.0..180.0).contains(&pairs::value(deg)) => pairs::value(deg),
                _ => return Err(String::from("negative hole: bottom is flat, or cone <deg> (the angle of the tip of the drill: cone 118)")),
            };
            if self.tip > 0.0 && self.through {
                return Err(String::from("negative hole: a hole right through has no bottom: give a depth with it"));
            }
        }
        Ok(())
    }
}

/// the plane a hole is made in: its mouth at this point, `out` the way out of it
fn plane(at: V3, out: V3) -> Result<Frame, String> {
    let v = unit(out).ok_or("negative hole: normal is the way out of the hole and has a length")?;
    let seed = if v[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = unit(on(seed, v, -space::dot(seed, v))).ok_or("negative hole: normal")?;
    Ok(Frame { o: at, u, v, n: space::cross(u, v) })
}

impl Project {
    /// a hole in space against the part it is made in: how deep it must be to go through, and where the skin lies at its mouth
    fn bore_meets(&self, b: &mut Bore, part: usize) -> Result<(), String> {
        let part = self.owner(part);
        let name = &self.nodes[part].name;
        // (the pose and the body of the part itself: the placed ones are old while a file is read)
        let body = self.nodes[part].kind.part().and_then(|d| d.part.as_ref()).ok_or(format!("negative hole: {name} has no body"))?;
        let there = b.moved(&inverse(&self.pose_of(part)));
        if b.through {
            let far = behind(&body.points, there.frame.o, there.frame.v);
            if far <= num!(length.contact.sheet_app) {
                return Err(format!("negative hole: there is no material of {name} behind its mouth: is the normal the way OUT of the hole?"));
            }
            b.depth = beyond(far);
        }
        // (only a mouth that is more than the hole has to stay where it is on its face: its skin is asked for in the part as `grown` sees it)
        b.gap = match b.through && b.mouth != Mouth::Plain {
            true => self.skins_of(part).and_then(|(skins, at)| Some(over(&skins, &b.moved(&inverse(&at)).frame)?.0)).unwrap_or(0.0),
            false => 0.0,
        };
        Ok(())
    }

    /// `negative hole ...`: a part of revolution with the shape of the hole, and the hole it cuts
    pub(super) fn negative_hole(&mut self, p: &Pairs, was: Was, before: &HashMap<String, String>) -> Result<String, String> {
        let part = self.find(p.get("of").map_or("", |v| v[0].trim_matches('"')))?;
        let at = point(p, "at").ok_or("negative hole: at is missing")?;
        let out = point(p, "normal").ok_or("negative hole: normal is the way out of the hole and has a length")?;
        let of = self.nodes[self.owner(part)].name.clone();
        let mut b = Bore { frame: plane(at, out)?, diameter: 0.0, depth: 0.0, through: false, mouth: Mouth::Plain, tip: 0.0, gap: 0.0, of, home: true };
        b.read(p)?;
        self.bore_meets(&mut b, part)?;
        b.outline()?;
        let name = match p.get("name").map(|n| n.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" ")) {
            Some(n) => self.given(&n, p.has(pairs::EXACT), None),
            None => self.made_name(&format!("Hole D{}", short(b.diameter))),
        };
        // it lies beside the part it cuts
        let parent = self.nodes[self.owner(part)].parent.filter(|&h| matches!(self.nodes[h].kind, Kind::Assembly) && self.member_of(h).is_none());
        let above = parent.map_or((ID, [0.0; 3]), |h| self.pose_of(h));
        let doc = b.doc(&name, self.height, self.quality)?;
        self.nodes.push(super::repeats::node(name.clone(), parent, Kind::Part(Box::new(doc)), seen_from(&above, &(ID, [0.0; 3]))));
        let tool = self.nodes.len() - 1;
        match self.negative_of(&[tool], part, was.clone(), before) {
            Ok(said) => Ok(format!("new part {name}: {said}")),
            Err(e) => {
                self.put_back(was);
                Err(e)
            }
        }
    }

    // the skins a hole of this part is measured against, and how the coordinates they are in stand in space
    fn skins_of(&self, part: usize) -> Option<(Vec<Skin>, Pose)> {
        let (skins, f) = self.nodes[part].kind.part()?.skins()?;
        Some((skins, after(&self.pose_of(part), &([[f.u[0], f.v[0], f.n[0]], [f.u[1], f.v[1], f.n[1]], [f.u[2], f.v[2], f.n[2]]], f.o))))
    }

    /// the numbers of the hole that this row is (an instance or a member of an array: those of the hole it repeats)
    pub(crate) fn bore_of(&self, row: usize) -> Option<&Bore> {
        self.nodes[self.owner(row)].kind.part()?.bore.as_ref()
    }

    /// a hole as it stands in space, its mouth where the part has its skin now
    pub(crate) fn bore_now(&self, row: usize) -> Option<Bore> {
        let row = self.owner(row);
        let b = self.nodes[row].kind.part()?.bore_seen()?.moved(&self.pose_of(row));
        let Some((skins, at)) = self.at_label(&b.of).and_then(|i| self.skins_of(i)) else { return Some(b) };
        let step = stepped(&skins, &b.moved(&inverse(&at)));
        Some(Bore { frame: Frame { o: space::along(b.frame.o, b.frame.v, step), ..b.frame }, ..b })
    }

    /// `negative change row "Hole D6.1" ...`: other numbers for a hole that is there. It stays the same row, where it is
    pub(super) fn change_hole(&mut self, p: &Pairs, was: Was, before: &HashMap<String, String>) -> Result<String, String> {
        let row = self.find(p.get("row").map_or("", |v| v[0].trim_matches('"')))?;
        let i = self.owner(row);
        let old = self.nodes[i].name.clone();
        let Some(had) = self.bore_of(i).cloned() else {
            return Err(match self.negatives().contains(&i) {
                true => format!("{old} takes material away, but it is no hole by numbers (it was drawn, or changed as a body): change its sketch or its step, or delete the row and make a hole (negative hole diameter ...)"),
                false => format!("{old} is no hole: negative change is for the rows that negative hole makes"),
            });
        };
        let mut b = had.clone();
        b.read(p)?;
        let pose = self.pose_of(i);
        let part = self.at_label(&b.of).filter(|&k| self.nodes[k].kind.part().is_some_and(|d| d.combined.iter().any(|c| c.1 == old)));
        if (p.has("at") || p.has("normal")) && self.nodes[i].kind.part().is_some_and(|d| d.mirror.is_some()) {
            return Err(format!("negative change: {old} is a mirror image: move the row instead (place row \"{old}\" dx <mm>)"));
        }
        if p.has("at") || p.has("normal") {
            let now = b.moved(&pose);
            b.frame = plane(point(p, "at").unwrap_or(now.frame.o), point(p, "normal").unwrap_or(now.frame.v))?;
            if let Some(k) = part {
                self.bore_meets(&mut b, k)?;
            }
            b = b.moved(&inverse(&pose));
        } else if b.through && !had.through {
            let k = part.ok_or(format!("negative change: {old} is not in {} any more: say how deep it is (depth <mm>)", b.of))?;
            let mut there = b.moved(&pose);
            self.bore_meets(&mut there, k)?;
            b.depth = there.depth;
        }
        if b == had {
            return Err(format!("{old} is {} already: nothing is changed", had.words()));
        }
        // a name that the program made of the diameter follows it; one that a person gave stays
        let made = |d: f64| format!("Hole D{}", short(d));
        let own = [made(had.diameter), undotted(&made(had.diameter))].contains(&self.split(i).0);
        let name = match p.get("name").map(|n| n.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" ")) {
            Some(n) => self.given(&n, p.has(pairs::EXACT), Some(&old)),
            None if own && b.diameter != had.diameter => self.numbered(&undotted(&made(b.diameter)), &[]),
            None => old.clone(),
        };
        if name != old {
            self.pinned = Some(name.clone());
        }
        let mut doc = b.doc(&name, self.height, self.quality)?;
        if let Kind::Part(d) = &mut self.nodes[i].kind {
            doc.keep_of(d)?;
            *d = Box::new(doc);
        }
        if name != old {
            self.relabel(i, name.clone());
        }
        let cut: Vec<String> = self.cuts_of(i);
        let proved = self.proved(was.clone(), before, "").and_then(|_| match self.fault(before, &name).filter(|_| !self.replaying) {
            Some(e) => {
                self.put_back(was);
                Err(e)
            }
            None => Ok(()),
        });
        proved?;
        let left: Vec<String> = cut.iter().filter_map(|c| Some(format!("{c}: {:.3} mm3", self.nodes[self.at_label(c)?].kind.part()?.part.as_ref()?.volume))).collect();
        let was_called = if name == old { String::new() } else { format!(" (it was {old})") };
        Ok(format!("{name}{was_called}: {} now, it was {}{}", b.words(), had.words(), if left.is_empty() { String::from("; it is in no part") } else { format!("; {}", left.join(", ")) }))
    }

    /// a part has another name: the holes made in it know it by that
    pub(super) fn bores_renamed(&mut self, old: &str, new: &str) {
        for d in self.nodes.iter_mut().filter_map(|n| match &mut n.kind { Kind::Part(d) => Some(d), _ => None }) {
            if let Some(b) = d.bore.as_mut().filter(|b| b.of == old) {
                b.of = new.to_string();
            }
        }
    }

    /// rows are gone: the parts that a negative body of them was taken from are whole again there. Which parts those are
    pub(super) fn holes_lost(&mut self, lost: &[String]) -> Vec<String> {
        let mut whole = vec![];
        for n in &mut self.nodes {
            let Kind::Part(d) = &mut n.kind else { continue };
            let had = d.combined.len();
            d.combined.retain(|c| c.0 != 'n' || !lost.contains(&c.1));
            if d.combined.len() < had {
                whole.push(n.name.clone());
            }
        }
        whole
    }

    /// the same for a full file of a version that left such a claim behind (up to 0.0.115): its rows are gone already
    pub(crate) fn forget_lost_holes(&mut self) {
        let named: Vec<String> = self.nodes.iter().filter_map(|n| n.kind.part()).flat_map(|d| &d.combined).filter(|c| c.0 == 'n' && self.at_label(&c.1).is_none()).map(|c| c.1.clone()).collect();
        if !named.is_empty() {
            self.holes_lost(&named);
        }
    }

    /// a full file of a version before 0.0.116 has the bodies of its holes and not their numbers: they stand in the lines of its log. A hole
    /// is found by its place, and taken only when these numbers make the very outline it has
    pub(crate) fn holes_known(&mut self) {
        let lines: Vec<(Pairs, V3)> = self.log.iter().filter(|l| l.starts_with("negative hole ")).filter_map(|l| {
            let p = super::repeats::asked_negative(l).ok()?;
            let at = point(&p, "at")?;
            Some((p, at))
        }).collect();
        if lines.is_empty() {
            return;
        }
        let holes = self.negatives();
        for i in holes {
            let name = self.nodes[i].name.clone();
            let of = self.nodes.iter().find(|n| n.kind.part().is_some_and(|d| d.combined.iter().any(|c| c.0 == 'n' && c.1 == name))).map(|n| n.name.clone());
            let Some((d, of)) = self.nodes[i].kind.part().filter(|d| d.bore.is_none()).zip(of) else { continue };
            let frame = d.first_frame();
            let known = lines.iter().filter(|l| space::dist(l.1, frame.o) < num!(length.same_point.model)).find_map(|(p, _)| {
                let mut b = Bore { frame, diameter: 0.0, depth: 0.0, through: false, mouth: Mouth::Plain, tip: 0.0, gap: 0.0, of: of.clone(), home: true };
                b.read(p).ok()?;
                if b.through {
                    // (the first point of the outline is the end of the hole)
                    b.depth = -pairs::tokens(d.history().first()?).iter().filter_map(|w| w.parse::<f64>().ok()).nth(1)?;
                }
                (b.doc(&name, OVER, self.quality).ok()?.history() == d.history()).then_some(b)
            });
            if let (Some(b), Kind::Part(d)) = (known, &mut self.nodes[i].kind) {
                d.bore = Some(b);
            }
        }
    }
}

#[cfg(test)]
#[path = "holes_tests.rs"]
mod tests;
