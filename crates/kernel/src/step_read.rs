// STEP reader: from a Part 21 text to kernel bodies, one per solid and placement.
// Clean room: written from the entity definitions of ISO 10303-42/-43 and AP214 (names and
// attribute order), no code of other readers. Anything the kernel cannot hold exactly is
// refused as a whole, naming the entity kind and its #number.

use crate::geom::{cross3, dot3, sub3};
use crate::model::*;
use crate::p21::{self, Ent, Val, P21};
use crate::step_place::{placements, Xf};
use std::collections::HashMap;
use std::fmt;

/// how far the reader goes (see PASSPORT-step-read.md): 1 planes and lines.
pub(crate) const READ_STAGE: u32 = 1;

/// why a STEP file was refused. `entity` is the #number of the entity that caused it (if one
/// did), `kind` its entity name (or a word for a problem of the whole file), `text` a
/// sentence for the user.
#[derive(Clone, Debug, PartialEq)]
pub struct StepRefusal {
    pub entity: Option<u64>,
    pub kind: String,
    pub text: String,
}

impl fmt::Display for StepRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.entity {
            Some(id) => write!(f, "#{} {}: {}", id, self.kind, self.text),
            None => write!(f, "{}: {}", self.kind, self.text),
        }
    }
}

impl std::error::Error for StepRefusal {}

fn refuse<T>(entity: Option<u64>, kind: &str, text: impl Into<String>) -> Result<T, StepRefusal> {
    Err(StepRefusal { entity, kind: kind.to_string(), text: text.into() })
}

/// one solid of the file at one place. `body` is in the coordinates of the file's top
/// (world). The ids of its pieces come from the file: `faces[i]` is the #number of the
/// ADVANCED_FACE that became `FaceId(i)`, `edges[i]` of the EDGE_CURVE of `EdgeId(i)`,
/// `vertices[i]` of the VERTEX_POINT of `VertexId(i)`. A solid placed twice gives two
/// `StepSolid`s with the same `brep` and `instance` 0 and 1.
#[derive(Clone, Debug)]
pub struct StepSolid {
    pub body: Body,
    /// #number of the MANIFOLD_SOLID_BREP or BREP_WITH_VOIDS
    pub brep: u64,
    /// which placement of that solid (0, 1, ... in the order the reader finds them)
    pub instance: u32,
    /// the name written in the solid entity (often empty)
    pub name: String,
    pub faces: Vec<u64>,
    pub edges: Vec<u64>,
    pub vertices: Vec<u64>,
}

/// what `read_step` gives: every solid at every place, and facts of the file
#[derive(Clone, Debug)]
pub struct StepModel {
    pub solids: Vec<StepSolid>,
    /// number of data entities in the file
    pub entities: usize,
    /// the length uncertainty the file states (mm), the smallest if several; 1e-7 if none
    pub uncertainty: f64,
    /// the largest distance (mm) of a vertex from its face surfaces and edge curves found
    /// by the check on reading
    pub max_gap: f64,
}

/// only the Part 21 text: the number of data entities, or why the text cannot be read
pub fn parse_step(bytes: &[u8]) -> Result<usize, StepRefusal> {
    let p = parse_text(bytes)?;
    Ok(p.order.len())
}

fn parse_text(bytes: &[u8]) -> Result<P21, StepRefusal> {
    let p = match p21::parse(bytes) {
        Ok(p) => p,
        Err(t) => return refuse(None, "text", t),
    };
    if let Some((id, r)) = p21::dangling(&p) {
        return refuse(Some(id), p.ents[&id].name(), format!("refers to #{} which is not in the file", r));
    }
    Ok(p)
}

// entity names the reader may meet but that do not change the shape: product data,
// presentation, units and the like. Their content is not read (units are, see below).
const IGNORED: &[&str] = &[
    "APPLICATION_CONTEXT",
    "APPLICATION_PROTOCOL_DEFINITION",
    "PRODUCT",
    "PRODUCT_CONTEXT",
    "PRODUCT_CATEGORY",
    "PRODUCT_RELATED_PRODUCT_CATEGORY",
    "PRODUCT_CATEGORY_RELATIONSHIP",
    "PRODUCT_DEFINITION",
    "PRODUCT_DEFINITION_CONTEXT",
    "PRODUCT_DEFINITION_FORMATION",
    "PRODUCT_DEFINITION_FORMATION_WITH_SPECIFIED_SOURCE",
    "PRODUCT_DEFINITION_SHAPE",
    "SHAPE_DEFINITION_REPRESENTATION",
    "SHAPE_REPRESENTATION",
    "ADVANCED_BREP_SHAPE_REPRESENTATION",
    "SHAPE_REPRESENTATION_RELATIONSHIP",
    "REPRESENTATION_RELATIONSHIP",
    "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION",
    "ITEM_DEFINED_TRANSFORMATION",
    "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION",
    "NEXT_ASSEMBLY_USAGE_OCCURRENCE",
    "MAPPED_ITEM",
    "REPRESENTATION_MAP",
    "REPRESENTATION",
    "REPRESENTATION_ITEM",
    "GEOMETRIC_REPRESENTATION_ITEM",
    "PROPERTY_DEFINITION",
    "PROPERTY_DEFINITION_REPRESENTATION",
    "DESCRIPTIVE_REPRESENTATION_ITEM",
    "MEASURE_REPRESENTATION_ITEM",
    "VALUE_REPRESENTATION_ITEM",
    "DERIVED_UNIT",
    "DERIVED_UNIT_ELEMENT",
    "DIMENSIONAL_EXPONENTS",
    "NAMED_UNIT",
    "SI_UNIT",
    "LENGTH_UNIT",
    "MASS_UNIT",
    "PLANE_ANGLE_UNIT",
    "SOLID_ANGLE_UNIT",
    "CONVERSION_BASED_UNIT",
    "LENGTH_MEASURE_WITH_UNIT",
    "PLANE_ANGLE_MEASURE_WITH_UNIT",
    "UNCERTAINTY_MEASURE_WITH_UNIT",
    "GEOMETRIC_REPRESENTATION_CONTEXT",
    "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT",
    "GLOBAL_UNIT_ASSIGNED_CONTEXT",
    "REPRESENTATION_CONTEXT",
    "MECHANICAL_DESIGN_GEOMETRIC_PRESENTATION_REPRESENTATION",
    "DRAUGHTING_MODEL",
    "STYLED_ITEM",
    "OVER_RIDING_STYLED_ITEM",
    "CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM",
    "PRESENTATION_STYLE_ASSIGNMENT",
    "SURFACE_STYLE_USAGE",
    "SURFACE_SIDE_STYLE",
    "SURFACE_STYLE_FILL_AREA",
    "FILL_AREA_STYLE",
    "FILL_AREA_STYLE_COLOUR",
    "COLOUR_RGB",
    "DRAUGHTING_PRE_DEFINED_COLOUR",
    "CURVE_STYLE",
    "DRAUGHTING_PRE_DEFINED_CURVE_FONT",
    "PRESENTATION_LAYER_ASSIGNMENT",
    "INVISIBILITY",
];

// entity names of shape geometry and topology and the stage from which the reader holds
// them. Names of a complex entity that only say what it also is (CURVE, SURFACE, ...) have
// stage 0: they decide nothing alone.
const SHAPE: &[(&str, u32)] = &[
    ("CARTESIAN_POINT", 1),
    ("DIRECTION", 1),
    ("VECTOR", 1),
    ("AXIS2_PLACEMENT_3D", 1),
    ("PLANE", 1),
    ("LINE", 1),
    ("VERTEX_POINT", 1),
    ("EDGE_CURVE", 1),
    ("ORIENTED_EDGE", 1),
    ("EDGE_LOOP", 1),
    ("FACE_BOUND", 1),
    ("FACE_OUTER_BOUND", 1),
    ("ADVANCED_FACE", 1),
    ("CLOSED_SHELL", 1),
    ("ORIENTED_CLOSED_SHELL", 1),
    ("MANIFOLD_SOLID_BREP", 1),
    ("BREP_WITH_VOIDS", 1),
    ("CYLINDRICAL_SURFACE", 2),
    ("CIRCLE", 2),
    ("CONICAL_SURFACE", 3),
    ("VERTEX_LOOP", 3),
    ("ELLIPSE", 4),
    ("B_SPLINE_CURVE_WITH_KNOTS", 5),
    ("B_SPLINE_CURVE", 5),
    ("RATIONAL_B_SPLINE_CURVE", 5),
    ("BOUNDED_CURVE", 5),
    ("SURFACE_CURVE", 5),
    ("SEAM_CURVE", 5),
    ("PCURVE", 5),
    ("SPHERICAL_SURFACE", 6),
    ("TOROIDAL_SURFACE", 6),
    ("B_SPLINE_SURFACE_WITH_KNOTS", 7),
    ("B_SPLINE_SURFACE", 7),
    ("RATIONAL_B_SPLINE_SURFACE", 7),
    ("BOUNDED_SURFACE", 7),
    ("CURVE", 0),
    ("SURFACE", 0),
];

fn shape_stage(name: &str) -> Option<u32> {
    SHAPE.iter().find(|s| s.0 == name).map(|s| s.1)
}

fn stage_words(s: u32) -> &'static str {
    match s {
        2 => "cylinders and circle edges come in stage 2",
        3 => "cones come in stage 3",
        4 => "ellipse edges come in stage 4",
        5 => "spline edges come in stage 5",
        6 => "spheres and tori come in stage 6",
        _ => "spline surfaces come in stage 7",
    }
}

// the first entity of the file (in file order) that the reader cannot take, with a count
// of every kind it cannot take
fn first_unsupported(p: &P21) -> Result<(), StepRefusal> {
    let mut first: Option<(u64, String, Option<u32>)> = None;
    let mut counts: Vec<(String, usize)> = Vec::new();
    for &id in &p.order {
        let e = &p.ents[&id];
        // the parts the reader cannot take; of a complex entity the telling ones (a rational
        // spline is named by its rational and knot parts, not by BOUNDED_CURVE)
        let mut bad: Vec<(&str, Option<u32>)> = Vec::new();
        for (name, _) in &e.parts {
            if IGNORED.contains(&name.as_str()) {
                continue;
            }
            let st = shape_stage(name);
            if matches!(st, Some(s) if s <= READ_STAGE) {
                continue;
            }
            bad.push((name.as_str(), st));
        }
        if bad.is_empty() {
            continue;
        }
        const SUPERTYPES: &[&str] = &["BOUNDED_CURVE", "BOUNDED_SURFACE", "B_SPLINE_CURVE", "B_SPLINE_SURFACE"];
        if bad.iter().any(|b| !SUPERTYPES.contains(&b.0)) {
            bad.retain(|b| !SUPERTYPES.contains(&b.0));
        }
        let name = bad.iter().map(|b| b.0).collect::<Vec<_>>().join("+");
        let st = if bad.iter().any(|b| b.1.is_none()) { None } else { bad.iter().filter_map(|b| b.1).max() };
        if first.is_none() {
            first = Some((id, name.clone(), st));
        }
        match counts.iter_mut().find(|c| c.0 == name) {
            Some(c) => c.1 += 1,
            None => counts.push((name, 1)),
        }
    }
    let Some((id, name, st)) = first else { return Ok(()) };
    let all: Vec<String> = counts.iter().map(|(n, c)| format!("{} x{}", n, c)).collect();
    let why = match st {
        Some(s) => format!("not supported yet ({}); unsupported in this file: {}", stage_words(s), all.join(", ")),
        None => format!("unknown to the reader; unsupported in this file: {}", all.join(", ")),
    };
    refuse(Some(id), &name, why)
}

// --- small accessors -------------------------------------------------------------------

pub(crate) struct Rd<'a> {
    pub p: &'a P21,
}

pub(crate) fn as_ref(v: &Val) -> Option<u64> {
    if let Val::Ref(r) = v {
        Some(*r)
    } else {
        None
    }
}

pub(crate) fn as_f64(v: &Val) -> Option<f64> {
    match v {
        Val::Real(x) => Some(*x),
        Val::Int(i) => Some(*i as f64),
        Val::Typed(_, b) => as_f64(b),
        _ => None,
    }
}

pub(crate) fn as_bool(v: &Val) -> Option<bool> {
    match v {
        Val::Enum(s) if s == "T" => Some(true),
        Val::Enum(s) if s == "F" => Some(false),
        _ => None,
    }
}

pub(crate) fn as_list(v: &Val) -> Option<&Vec<Val>> {
    if let Val::List(l) = v {
        Some(l)
    } else {
        None
    }
}

fn unit3(v: Vec3) -> Option<Vec3> {
    let l = dot3(v, v).sqrt();
    if l > 1e-12 && l.is_finite() {
        Some([v[0] / l, v[1] / l, v[2] / l])
    } else {
        None
    }
}

impl<'a> Rd<'a> {
    pub fn ent(&self, id: u64) -> Result<&'a Ent, StepRefusal> {
        match self.p.ents.get(&id) {
            Some(e) => Ok(e),
            None => refuse(Some(id), "reference", "is not in the file"),
        }
    }

    /// a simple entity that must be one of `names`: its name and parameters
    pub fn simple(&self, id: u64, names: &[&str]) -> Result<(&'a str, &'a [Val]), StepRefusal> {
        let e = self.ent(id)?;
        if e.is_complex() || !names.contains(&e.name()) {
            let what = if e.is_complex() { "a complex entity".to_string() } else { e.name().to_string() };
            return refuse(Some(id), &what, format!("found where {} was expected", names.join(" or ")));
        }
        Ok((e.parts[0].0.as_str(), &e.parts[0].1))
    }

    pub fn bad<T>(&self, id: u64, what: &str) -> Result<T, StepRefusal> {
        let name = self.p.ents.get(&id).map(|e| e.name().to_string()).unwrap_or_default();
        refuse(Some(id), &name, what.to_string())
    }

    pub fn arg<'b>(&self, id: u64, params: &'b [Val], k: usize) -> Result<&'b Val, StepRefusal> {
        match params.get(k) {
            Some(v) => Ok(v),
            None => self.bad(id, &format!("has too few parameters (no parameter {})", k + 1)),
        }
    }

    pub fn ref_at(&self, id: u64, params: &[Val], k: usize) -> Result<u64, StepRefusal> {
        match as_ref(self.arg(id, params, k)?) {
            Some(r) => Ok(r),
            None => self.bad(id, &format!("parameter {} is not a reference", k + 1)),
        }
    }

    pub fn bool_at(&self, id: u64, params: &[Val], k: usize) -> Result<bool, StepRefusal> {
        match as_bool(self.arg(id, params, k)?) {
            Some(b) => Ok(b),
            None => self.bad(id, &format!("parameter {} is not .T. or .F.", k + 1)),
        }
    }

    pub fn f64_at(&self, id: u64, params: &[Val], k: usize) -> Result<f64, StepRefusal> {
        match as_f64(self.arg(id, params, k)?) {
            Some(x) if x.is_finite() => Ok(x),
            _ => self.bad(id, &format!("parameter {} is not a number", k + 1)),
        }
    }

    pub fn refs_at(&self, id: u64, params: &[Val], k: usize) -> Result<Vec<u64>, StepRefusal> {
        let Some(l) = as_list(self.arg(id, params, k)?) else { return self.bad(id, &format!("parameter {} is not a list", k + 1)) };
        let mut out = Vec::with_capacity(l.len());
        for v in l {
            match as_ref(v) {
                Some(r) => out.push(r),
                None => return self.bad(id, &format!("parameter {} holds something that is not a reference", k + 1)),
            }
        }
        Ok(out)
    }

    fn triple(&self, id: u64, params: &[Val]) -> Result<Vec3, StepRefusal> {
        let Some(l) = as_list(self.arg(id, params, 1)?) else { return self.bad(id, "coordinates are not a list") };
        if l.len() != 3 {
            return self.bad(id, &format!("has {} coordinates; only 3D is read", l.len()));
        }
        let mut v = [0.0; 3];
        for k in 0..3 {
            match as_f64(&l[k]) {
                Some(x) if x.is_finite() => v[k] = x,
                _ => return self.bad(id, "a coordinate is not a number"),
            }
        }
        Ok(v)
    }

    pub fn point(&self, id: u64) -> Result<Vec3, StepRefusal> {
        let (_, p) = self.simple(id, &["CARTESIAN_POINT"])?;
        self.triple(id, p)
    }

    pub fn direction(&self, id: u64) -> Result<Vec3, StepRefusal> {
        let (_, p) = self.simple(id, &["DIRECTION"])?;
        let d = self.triple(id, p)?;
        match unit3(d) {
            Some(u) => Ok(u),
            None => self.bad(id, "is a direction of length zero"),
        }
    }

    /// an AXIS2_PLACEMENT_3D as origin and a right-handed unit frame (x, y, z)
    pub fn frame(&self, id: u64) -> Result<Xf, StepRefusal> {
        let (_, p) = self.simple(id, &["AXIS2_PLACEMENT_3D"])?;
        let o = self.point(self.ref_at(id, p, 1)?)?;
        let z = match self.arg(id, p, 2)? {
            Val::Unset => [0.0, 0.0, 1.0],
            v => match as_ref(v) {
                Some(r) => self.direction(r)?,
                None => return self.bad(id, "axis is not a reference"),
            },
        };
        let x0 = match self.arg(id, p, 3)? {
            Val::Unset => {
                // the standard's default: the x axis, or the y axis if z is along x
                if z[0].abs() > 1.0 - 1e-9 && z[1].abs() < 1e-6 && z[2].abs() < 1e-6 {
                    [0.0, 1.0, 0.0]
                } else {
                    [1.0, 0.0, 0.0]
                }
            }
            v => match as_ref(v) {
                Some(r) => self.direction(r)?,
                None => return self.bad(id, "ref_direction is not a reference"),
            },
        };
        let k = dot3(x0, z);
        let Some(x) = unit3([x0[0] - k * z[0], x0[1] - k * z[1], x0[2] - k * z[2]]) else {
            return self.bad(id, "axis and ref_direction are parallel");
        };
        let y = cross3(z, x);
        Ok(Xf { o, x, y, z })
    }
}

// --- the solids ------------------------------------------------------------------------

/// read a STEP file (bytes of the Part 21 text) into kernel bodies. Refused as a whole when
/// anything in it cannot be held exactly; the refusal names the entity.
pub fn read_step(bytes: &[u8]) -> Result<StepModel, StepRefusal> {
    let p = parse_text(bytes)?;
    first_unsupported(&p)?;
    let rd = Rd { p: &p };
    let solid_ids: Vec<u64> =
        p.order.iter().copied().filter(|id| matches!(p.ents[id].name(), "MANIFOLD_SOLID_BREP" | "BREP_WITH_VOIDS") && !p.ents[id].is_complex()).collect();
    if solid_ids.is_empty() {
        return refuse(None, "file", "holds no solid (MANIFOLD_SOLID_BREP or BREP_WITH_VOIDS)");
    }
    let places = placements(&rd, &solid_ids)?;
    let mut solids = Vec::new();
    let mut max_gap: f64 = 0.0;
    let mut uncertainty = f64::INFINITY;
    for &sid in &solid_ids {
        let Some(pl) = places.get(&sid) else { continue };
        uncertainty = uncertainty.min(pl.uncertainty);
        let (body, ids, name, edge_gap) = build_solid(&rd, sid)?;
        if edge_gap > pl.uncertainty {
            return rd.bad(sid, &format!("has a vertex {:.3e} mm away from the curve of its edge (the file allows {:.1e})", edge_gap, pl.uncertainty));
        }
        if body.check().is_err() {
            return rd.bad(sid, "is not a closed solid: an edge is not used exactly once each way, or a loop is open");
        }
        let gap = crate::step_check::check_read(&body, pl.uncertainty).map_err(|t| StepRefusal { entity: Some(sid), kind: p.ents[&sid].name().to_string(), text: t })?;
        max_gap = max_gap.max(gap).max(edge_gap);
        for (k, xf) in pl.world.iter().enumerate() {
            let placed = if xf.is_identity() {
                body.clone()
            } else {
                match body.placed(xf.o, xf.x, xf.y, xf.z) {
                    Ok(b) => b,
                    Err(_) => return rd.bad(sid, "cannot be moved to its place in the assembly"),
                }
            };
            solids.push(StepSolid {
                body: placed,
                brep: sid,
                instance: k as u32,
                name: name.clone(),
                faces: ids.0.clone(),
                edges: ids.1.clone(),
                vertices: ids.2.clone(),
            });
        }
    }
    if solids.is_empty() {
        return refuse(None, "file", "no solid is placed in any shape representation");
    }
    if !uncertainty.is_finite() {
        uncertainty = 1e-7;
    }
    Ok(StepModel { solids, entities: p.order.len(), uncertainty, max_gap })
}

type Ids = (Vec<u64>, Vec<u64>, Vec<u64>);

struct Build<'a, 'b> {
    rd: &'b Rd<'a>,
    body: Body,
    edge_of: HashMap<u64, EdgeId>,
    vert_of: HashMap<u64, VertexId>,
    ids: Ids,
    // largest distance of a vertex from the curve of its edge
    gap: f64,
}

fn build_solid(rd: &Rd, sid: u64) -> Result<(Body, Ids, String, f64), StepRefusal> {
    let (kind, p) = rd.simple(sid, &["MANIFOLD_SOLID_BREP", "BREP_WITH_VOIDS"])?;
    let name = match p.first() {
        Some(Val::Str(s)) => s.clone(),
        _ => String::new(),
    };
    // (closed shell, flipped)
    let mut shells = vec![shell_of(rd, rd.ref_at(sid, p, 1)?)?];
    if kind == "BREP_WITH_VOIDS" {
        for v in rd.refs_at(sid, p, 2)? {
            shells.push(shell_of(rd, v)?);
        }
    }
    let mut b = Build { rd, body: Body::empty(), edge_of: HashMap::new(), vert_of: HashMap::new(), ids: (vec![], vec![], vec![]), gap: 0.0 };
    for (shell, flip) in shells {
        let (_, sp) = rd.simple(shell, &["CLOSED_SHELL"])?;
        for f in rd.refs_at(shell, sp, 1)? {
            b.face(f, flip)?;
        }
    }
    Ok((b.body, b.ids, name, b.gap))
}

// a CLOSED_SHELL, or an ORIENTED_CLOSED_SHELL around one: (closed shell, faces flipped)
fn shell_of(rd: &Rd, id: u64) -> Result<(u64, bool), StepRefusal> {
    let (kind, p) = rd.simple(id, &["CLOSED_SHELL", "ORIENTED_CLOSED_SHELL"])?;
    if kind == "CLOSED_SHELL" {
        return Ok((id, false));
    }
    let inner = rd.ref_at(id, p, 2)?;
    let orient = rd.bool_at(id, p, 3)?;
    let (s, f) = shell_of(rd, inner)?;
    Ok((s, f != !orient))
}

impl<'a, 'b> Build<'a, 'b> {
    fn vertex(&mut self, id: u64) -> Result<VertexId, StepRefusal> {
        if let Some(&v) = self.vert_of.get(&id) {
            return Ok(v);
        }
        let (_, p) = self.rd.simple(id, &["VERTEX_POINT"])?;
        let pt = self.rd.point(self.rd.ref_at(id, p, 1)?)?;
        let v = self.body.push_vertex(pt);
        self.vert_of.insert(id, v);
        self.ids.2.push(id);
        Ok(v)
    }

    fn edge(&mut self, id: u64) -> Result<EdgeId, StepRefusal> {
        if let Some(&e) = self.edge_of.get(&id) {
            return Ok(e);
        }
        let rd = self.rd;
        let (_, p) = rd.simple(id, &["EDGE_CURVE"])?;
        let v1 = self.vertex(rd.ref_at(id, p, 1)?)?;
        let v2 = self.vertex(rd.ref_at(id, p, 2)?)?;
        let curve = rd.ref_at(id, p, 3)?;
        let _same_sense = rd.bool_at(id, p, 4)?;
        let (ck, cp) = rd.simple(curve, &["LINE"])?;
        let (a, b) = (self.body.pos(v1), self.body.pos(v2));
        let edge = match ck {
            _ => {
                if v1 == v2 {
                    return rd.bad(id, "is a straight edge that starts and ends in one vertex");
                }
                let origin = rd.point(rd.ref_at(curve, cp, 1)?)?;
                let vec = rd.ref_at(curve, cp, 2)?;
                let (_, vp) = rd.simple(vec, &["VECTOR"])?;
                let dir = rd.direction(rd.ref_at(vec, vp, 1)?)?;
                self.gap = self.gap.max(line_gap(a, origin, dir)).max(line_gap(b, origin, dir));
                Edge::Line { from: v1, to: v2 }
            }
        };
        let e = self.body.push_edge(edge);
        self.edge_of.insert(id, e);
        self.ids.1.push(id);
        Ok(e)
    }

    // the loop of a bound, as the kernel walks it (material on the left seen from outside)
    fn bound(&mut self, id: u64, flip: bool) -> Result<(Loop, bool), StepRefusal> {
        let rd = self.rd;
        let (kind, p) = rd.simple(id, &["FACE_BOUND", "FACE_OUTER_BOUND"])?;
        let lp = rd.ref_at(id, p, 1)?;
        let orient = rd.bool_at(id, p, 2)?;
        let (_, lpp) = rd.simple(lp, &["EDGE_LOOP"])?;
        let mut l: Loop = Vec::new();
        for oe in rd.refs_at(lp, lpp, 1)? {
            let (_, op) = rd.simple(oe, &["ORIENTED_EDGE"])?;
            let ec = rd.ref_at(oe, op, 3)?;
            let o = rd.bool_at(oe, op, 4)?;
            let e = self.edge(ec)?;
            l.push((e, !o));
        }
        if l.is_empty() {
            return rd.bad(lp, "is an empty loop");
        }
        if orient == flip {
            l.reverse();
            for x in l.iter_mut() {
                x.1 = !x.1;
            }
        }
        Ok((l, kind == "FACE_OUTER_BOUND"))
    }

    fn face(&mut self, id: u64, flip: bool) -> Result<(), StepRefusal> {
        let rd = self.rd;
        let (_, p) = rd.simple(id, &["ADVANCED_FACE"])?;
        let bounds = rd.refs_at(id, p, 1)?;
        let surf = rd.ref_at(id, p, 2)?;
        let same = rd.bool_at(id, p, 3)?;
        let (_, sp) = rd.simple(surf, &["PLANE"])?;
        let fr = rd.frame(rd.ref_at(surf, sp, 1)?)?;
        let s = if same != flip { 1.0 } else { -1.0 };
        let normal = [s * fr.z[0], s * fr.z[1], s * fr.z[2]];
        let surface = Surface::Plane { origin: fr.o, normal };
        let mut loops = Vec::new();
        let mut marked = Vec::new();
        for b in bounds {
            let (l, outer) = self.bound(b, flip)?;
            loops.push(l);
            marked.push(outer);
        }
        if loops.is_empty() {
            return rd.bad(id, "has no bound");
        }
        // the outer loop: the one marked FACE_OUTER_BOUND, else the one enclosing the most area
        let k = match marked.iter().filter(|&&m| m).count() {
            1 => marked.iter().position(|&m| m).unwrap_or(0),
            0 => {
                let mut best = 0;
                let mut best_a = f64::NEG_INFINITY;
                for (i, l) in loops.iter().enumerate() {
                    let a = dot3(self.body.loop_vector_area(l), normal);
                    if a > best_a {
                        best_a = a;
                        best = i;
                    }
                }
                best
            }
            _ => return rd.bad(id, "has more than one FACE_OUTER_BOUND"),
        };
        let outer = loops.remove(k);
        self.body.push_face(Face { surface, outward: true, outer, inner: loops });
        self.ids.0.push(id);
        Ok(())
    }
}

// distance of p from the line through o along the unit d
fn line_gap(p: Vec3, o: Vec3, d: Vec3) -> f64 {
    let v = sub3(p, o);
    let c = cross3(v, d);
    dot3(c, c).sqrt()
}
