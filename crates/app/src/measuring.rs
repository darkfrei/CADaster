// MEASURING IN SPACE: `measure box` (the box round a part or a mesh, or round all that is shown), `measure distance` between any two things
// (the smallest distance: points, edges, faces, whole parts, meshes), `measure compare` (how far one part or mesh lies off another).
// A child of measure.rs, whose way of naming things and drawing the last distance it uses. The numbers come from the kernel (apart.rs:
// walked over the exact surfaces; net_tree.rs: triangles).
use super::*;
use cadaster_kernel::{apart, extent, EdgeId, FaceId, NetTree, Thing as Solid};
use std::sync::Arc;

const BOX: Form = Form {
    cmd: "measure box",
    example: "measure box   or   measure box row \"Hull.1\"   or   measure box all   (the active part; a row of a part or a mesh; everything that is shown)",
    names: &[("row", 1), ("all", 0)],
    repeat: &["row"],
    text: &["row"],
};
const APART: Form = Form {
    cmd: "measure distance",
    example: "measure distance point 0 0 0 point 10 5 0   or   measure distance point 0 0 0 face 3   or   measure distance face 3 \"A.1\" face 5 \"B.1\"   or   measure distance row \"A.1\" row \"B.1\"   or   measure distance edge 8 face 3 nearest   (the smallest distance between two things: point, edge, face, row; without nearest one edge and one flat face are measured from the middle of the edge)",
    names: &[("point", 3), ("edge", REST), ("face", REST), ("row", 1), ("nearest", 0)],
    repeat: &["point", "edge", "face", "row"],
    text: &["edge", "face", "row"],
};
const COMPARE: Form = Form {
    cmd: "measure compare",
    example: "measure compare row \"Hull.1\" with \"Boat.1\"   or   measure compare row \"Hull.1\" with \"Boat.1\" within 0.2 points 50000   (how far the surfaces of two parts or meshes lie off each other, both ways, where they stand; within: how much of the area lies farther off than this)",
    names: &[("row", 1), ("with", 1), ("within", 1), ("points", 1)],
    repeat: &[],
    text: &["row", "with"],
};

/// places that are looked at on every side of a comparison when the line does not say
const POINTS: usize = 20_000;

/// a thing with its body moved to where it stands
enum Held {
    Point(V3),
    Edge(Body, u32),
    Face(Body, u32),
    Whole(Body),
    Net(Arc<NetTree>),
}

impl Held {
    fn thing(&self) -> Solid<'_> {
        match self {
            Held::Point(p) => Solid::Point(*p),
            Held::Edge(b, e) => Solid::Edge(b, EdgeId(*e)),
            Held::Face(b, f) => Solid::Face(b, FaceId(*f)),
            Held::Whole(b) => Solid::Body(b),
            Held::Net(n) => Solid::Net(n),
        }
    }
}

fn mm3(p: V3) -> String {
    p.map(mm6).join(" ")
}
// a distance: to six places, in which the rounding of the computer has no say
fn mm6(v: f64) -> String {
    let s = format!("{:.6}", (v * 1e6).round() / 1e6 + 0.0);
    String::from(s.trim_end_matches('0').trim_end_matches('.'))
}

/// is this a distance of the kind of 0.0.24 (from the middle of one edge square to one flat face)
pub(super) fn is_square(args: &[String]) -> bool {
    let count = |w: &str| args.iter().filter(|a| *a == w).count();
    count("edge") == 1 && count("face") == 1 && count("point") + count("nearest") == 0
}

impl App {
    // the body of a row where it stands in space
    fn body_in_space(&self, node: usize) -> Result<Body, String> {
        let (p, place) = self.angle_body(node).map_err(|e| e.replacen("measure angle", "measure", 1))?;
        if p.solid.faces.is_empty() {
            return Err(format!("{} has no body", self.project.nodes[node].name));
        }
        let o = place.put([0.0; 3]);
        let ways = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|v| place.way(v));
        // (a body that stands where it was built keeps its numbers to the last digit)
        if o == [0.0; 3] && ways == [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
            return Ok(p.solid.clone());
        }
        p.solid.placed(o, ways[0], ways[1], ways[2]).map_err(|e| String::from(crate::model::why(e)))
    }

    fn held_row(&self, name: &str) -> Result<(usize, Held), String> {
        let i = self.project.find(name.trim_matches('"'))?;
        Ok((i, if self.project.mesh_row(i).is_some() { Held::Net(self.project.mesh_tree(i)?) } else { Held::Whole(self.body_in_space(i)?) }))
    }

    /// the rows with bodies a question about this row is about: itself, or everything an assembly or an array holds where it stands, as
    /// a picture and the files of it have it (Project::written_rows)
    pub(crate) fn things_in(&self, row: usize) -> Result<Vec<usize>, String> {
        if !self.project.holds_many(row) {
            return Ok(vec![row]);
        }
        let all: Vec<usize> = self.project.written_rows(Some(row), &self.not_exported()).into_iter().filter(|&r| self.part_of(r).is_some()).collect();
        if all.is_empty() {
            return Err(format!("{} holds no body that is shown", self.project.nodes[row].name));
        }
        Ok(all)
    }

    pub(super) fn box_answer(&self, args: &[String]) -> Result<(String, Option<(V3, V3, f64)>), String> {
        let p = pairs::parse(&BOX, args)?;
        let named: Vec<&String> = p.items.iter().filter(|i| i.0 == "row").filter_map(|i| i.1.first()).collect();
        let mut rows: Vec<usize> = match (p.has("all"), named.is_empty()) {
            (true, true) => (0..self.project.nodes.len()).filter(|&i| self.project.visible(i) && !self.project.is_sketch(i) && (self.part_of(i).is_some() || self.project.mesh_shown(i).is_some())).collect(),
            (true, false) => return Err(pairs::refuse(&BOX, "all or row, not both")),
            (false, true) if self.project.has_part() => vec![self.project.part],
            (false, true) => return Err(pairs::refuse(&BOX, "no part is active: say which row, or all")),
            _ => named.iter().map(|n| self.project.find(n.trim_matches('"'))).collect::<Result<_, _>>()?,
        };
        // an assembly or an array: everything in it
        let held = rows.iter().any(|&i| self.project.holds_many(i));
        let named_rows = std::mem::take(&mut rows);
        for i in named_rows {
            let all = if held { self.things_in(i).map_err(|e| format!("measure box: {e}"))? } else { vec![i] };
            rows.extend(all.into_iter().filter(|r| !held || !rows.contains(r)).collect::<Vec<_>>());
        }
        if rows.is_empty() {
            return Err(String::from("measure box: nothing is shown"));
        }
        let (mut lo, mut hi, mut within) = ([f64::MAX; 3], [f64::MIN; 3], 0.0f64);
        for &i in &rows {
            let [a, b] = if self.project.mesh_row(i).is_some() {
                self.project.mesh_tree(i).map_err(|e| format!("measure box: {e}"))?.net.bounds().ok_or("measure box: a mesh without triangles")?
            } else {
                let (e, w) = extent(&self.body_in_space(i).map_err(|e| format!("measure box: {e}"))?).map_err(|e| format!("measure box: {}: {e}", self.project.nodes[i].name))?;
                within = within.max(w);
                e
            };
            (0..3).for_each(|k| (lo[k], hi[k]) = (lo[k].min(a[k]), hi[k].max(b[k])));
        }
        let what = if held {
            let named = if named.is_empty() { String::from("what is active") } else { named.iter().map(|n| n.trim_matches('"')).collect::<Vec<_>>().join(", ") };
            format!("{named}, {}", crate::picture_export::count(rows.len(), "thing"))
        } else if rows.len() == 1 { self.project.nodes[rows[0]].name.clone() } else { format!("{} rows", rows.len()) };
        let size = [0, 1, 2].map(|k| hi[k] - lo[k]);
        let off = if within > 0.0 { format!("; a free surface could only be followed by its triangles: right within {} mm", mm6(within)) } else { String::new() };
        let text = format!("box of {what}: from {} to {}, size {} x {} x {} mm, middle {}{off} (along x, y and z of the project)", mm3(lo), mm3(hi), mm6(size[0]), mm6(size[1]), mm6(size[2]), mm3(half(lo, hi)));
        Ok((text, Some((lo, hi, len(size)))))
    }

    /// the smallest distance between any two things
    pub(super) fn apart_answer(&self, args: &[String]) -> Result<(String, (V3, V3, f64)), String> {
        let p = pairs::parse(&APART, args)?;
        let no = |what: &str| Err(pairs::refuse(&APART, what));
        let mut found: Vec<(String, Held, Option<Thing>)> = vec![];
        let rows: Vec<&String> = p.items.iter().filter(|i| i.0 == "row").filter_map(|i| i.1.first()).collect();
        let things = p.items.iter().filter(|i| matches!(i.0, "point" | "edge" | "face")).count();
        // (one row behind two things says whose they are, as in measure angle)
        let common = if things == 2 && rows.len() == 1 { rows.first().map(|r| r.as_str()) } else { None };
        for (name, v) in &p.items {
            match *name {
                "point" => {
                    let q = [0, 1, 2].map(|i| v[i].replace(',', ".").parse::<f64>().unwrap_or(f64::NAN));
                    if !q.iter().all(|x| x.is_finite()) {
                        return no("a point has three numbers");
                    }
                    found.push((format!("the point {}", mm3(q)), Held::Point(q), None));
                }
                "edge" | "face" => {
                    let (v, row) = match v.split_last() {
                        Some((l, rest)) if l.starts_with('"') => (rest, Some(l.as_str())),
                        _ => (&v[..], common),
                    };
                    let t = self.angle_thing(name, v, row).map_err(|e| match e.contains(ANGLE.example) {
                        true => pairs::refuse(&APART, &format!("{name} {} names no {name}", v.join(" "))),
                        false => e.replacen("measure angle", "measure distance", 1),
                    })?;
                    let b = self.body_in_space(t.node).map_err(|e| format!("measure distance: {e}"))?;
                    found.push((t.said.clone(), if t.face { Held::Face(b, t.id) } else { Held::Edge(b, t.id) }, Some(t)));
                }
                "row" if common.is_none() => {
                    let (i, h) = self.held_row(&v[0]).map_err(|e| format!("measure distance: {e}"))?;
                    found.push((self.project.nodes[i].name.clone(), h, None));
                }
                _ => {}
            }
        }
        let [a, b] = &found[..] else { return no("it goes from one edge to one flat face, or it is the smallest one between two things: point <x> <y> <z>, edge <n>, face <n>, row <name>") };
        let d = apart(a.1.thing(), b.1.thing()).map_err(|e| format!("measure distance: {e}"))?;
        let mut text = match d.far < 5e-10 {
            true => format!("{} and {} touch or run through each other, at {}: distance 0", a.0, b.0, mm3(d.at[0])),
            false => format!("smallest distance {} mm: from {} on {} to {} on {}", mm6(d.far), mm3(d.at[0]), a.0, mm3(d.at[1]), b.0),
        };
        if d.within > 0.0 {
            text += &format!("; within {} mm: a surface could only be followed by its triangles", mm6(d.within));
        }
        // square to a flat face, wherever its outline ends
        let plane = |x: &(String, Held, Option<Thing>)| x.2.as_ref().filter(|t| t.sort == Sort::Plane).map(|t| (t.way[1], t.at));
        text += &match (plane(a), plane(b), &a.1, &b.1) {
            (Some((n, o)), _, _, Held::Point(q)) | (_, Some((n, o)), Held::Point(q), _) => format!("; square to the plane of the face {} mm", mm6(dot(sub(*q, o), n).abs())),
            (Some((n, o)), Some((m, q)), ..) if len(cross(n, m)) < num!(angle.parallel.model) => format!("; the two planes are parallel, {} mm apart", mm6(dot(sub(q, o), n).abs())),
            _ => String::new(),
        };
        if let (Held::Point(p), Held::Point(q)) = (&a.1, &b.1) {
            text += &format!("; along x y z: {}", mm3(sub(*q, *p)));
        }
        Ok((text, (d.at[0], d.at[1], d.far)))
    }

    pub(super) fn compare_answer(&self, args: &[String]) -> Result<(String, (V3, V3, f64)), String> {
        let p = pairs::parse(&COMPARE, args)?;
        let number = |n: &str| p.one(n).map(|t| t.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0).ok_or_else(|| pairs::refuse(&COMPARE, &format!("{n} is a number above 0")))).transpose();
        let count = number("points")?.map_or(POINTS, |v| v.min(2e6) as usize);
        let with = p.one("with").ok_or_else(|| pairs::refuse(&COMPARE, "with is missing: the part or the mesh it is compared with"))?;
        let row = match p.one("row") {
            Some(r) => r.to_string(),
            None if self.project.has_part() => self.project.nodes[self.project.part].name.clone(),
            None => return Err(pairs::refuse(&COMPARE, "row is missing, and no part is active")),
        };
        let mut nets = vec![];
        for r in [row.as_str(), with] {
            let (i, h) = self.held_row(r).map_err(|e| format!("measure compare: {e}"))?;
            let name = self.project.nodes[i].name.clone();
            nets.push(match h {
                Held::Net(n) => (name, n, 0.0),
                Held::Whole(b) => {
                    let size = self.extent(i).map_or(1.0, len);
                    // fine enough that the triangles say nothing of their own
                    let chord = (size * 1e-5).max(self.set.n("measure.compare_chord_mm"));
                    let m = b.mesh_checked(chord).map_err(|e| format!("measure compare: {name}: {}", crate::model::why(e)))?;
                    (name, Arc::new(NetTree::new(cadaster_kernel::Net { points: m.points, triangles: m.triangles, empty: 0 })), chord)
                }
                _ => return Err(String::from("measure compare: two rows")),
            });
        }
        let [(a, x, ca), (b, y, cb)] = &nets[..] else { return Err(String::from("measure compare: two rows")) };
        if Arc::ptr_eq(x, y) || a == b {
            return Err(format!("measure compare: {a} is compared with itself"));
        }
        let within = number("within")?;
        let tol = within.unwrap_or(self.set.n("measure.compare_within_mm"));
        let off = |s: &Arc<NetTree>, t: &Arc<NetTree>| s.off(t, count, tol).ok_or_else(|| String::from("measure compare: there are no triangles"));
        let (there, back) = (off(x, y)?, off(y, x)?);
        let one = |a: &str, b: &str, o: &cadaster_kernel::NetOff| {
            let side = |w: &str, s: &Option<(f64, V3, V3)>| s.filter(|s| s.0 >= 5e-7).map_or(String::new(), |s| format!(", {w} by {} at {}", mm6(s.0), mm3(s.1)));
            let ways = match o.outside.is_some() || o.inside.is_some() {
                true => format!("{}{}", side(&format!("outside {b}"), &o.outside), side("inside", &o.inside)),
                false => format!(" at {}", mm3(o.most.1)),
            };
            format!("{a} off {b}: at most {} mm{ways}; mean {} mm, {} % of its area farther than {} mm", mm6(o.most.0), mm6(o.mean), short((o.over * 1e4).round() / 100.0), mm6(tol))
        };
        let worst = if there.most.0 >= back.most.0 { &there } else { &back };
        let chord = ca + cb;
        let by = if chord > 0.0 { format!("; bodies as triangles within {} mm", mm6(chord)) } else { String::new() };
        let default = if within.is_none() { format!(" (by default: within {})", mm6(tol)) } else { String::new() };
        Ok((format!("largest distance {} mm. {}. {}. ({} + {} places{by}){default}", mm6(worst.most.0), one(a, b, &there), one(b, a, &back), there.places, back.places), (worst.most.1, worst.most.2, worst.most.0)))
    }
}

#[cfg(test)]
#[path = "measuring_tests.rs"]
mod tests;
