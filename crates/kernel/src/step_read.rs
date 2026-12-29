// STEP reader: from a Part 21 text to kernel bodies, one per solid and placement.
// Clean room: written from the entity definitions of ISO 10303-42/-43 and AP214 (names and
// attribute order), no code of other readers. Anything the kernel cannot hold exactly is
// refused as a whole, naming the entity kind and its #number.

use crate::geom::{cross3, dot3};
use crate::model::*;
use crate::p21::{self, Ent, Val, P21};
use std::collections::HashSet;
use crate::step_build::build_solid;
use crate::step_check::Where;
use crate::step_place::{Graph, Xf};
use std::fmt;
use crate::space;

/// how far the reader goes (see PASSPORT-step-read.md): 1 planes and lines, 2 cylinders
/// and circles, 3 cones (and cone tips as vertex loops), 4 ellipses, hyperbolas, parabolas
/// (also quadratic B-splines that are proved to be one of them), 5 B-spline edges, 6 spheres and
/// tori, 7 spline surfaces.
pub(crate) const READ_STAGE: u32 = 7;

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
    ("HYPERBOLA", 4),
    ("PARABOLA", 4),
    ("B_SPLINE_CURVE_WITH_KNOTS", 5),
    ("B_SPLINE_CURVE", 5),
    ("RATIONAL_B_SPLINE_CURVE", 5),
    ("BOUNDED_CURVE", 5),
    ("SURFACE_CURVE", 5),
    ("SEAM_CURVE", 5),
    ("INTERSECTION_CURVE", 5),
    ("SPHERICAL_SURFACE", 6),
    ("TOROIDAL_SURFACE", 6),
    ("DEGENERATE_TOROIDAL_SURFACE", 6),
    ("B_SPLINE_SURFACE_WITH_KNOTS", 7),
    ("B_SPLINE_SURFACE", 7),
    ("RATIONAL_B_SPLINE_SURFACE", 7),
    ("BOUNDED_SURFACE", 7),
    // (step_swept.rs says which curves in them)
    ("SURFACE_OF_REVOLUTION", 7),
    ("SURFACE_OF_LINEAR_EXTRUSION", 7),
    ("TRIMMED_CURVE", 7),
    ("AXIS1_PLACEMENT", 7),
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

/// curves written as a curve in space plus its pictures on the faces: only the first (the
/// curve in space) is read, the pictures are not followed
pub(crate) const CURVE_WRAPS: &[&str] = &["SURFACE_CURVE", "SEAM_CURVE", "INTERSECTION_CURVE"];

// every entity reachable from `roots` through references
pub(crate) fn reachable(p: &P21, roots: &[u64]) -> HashSet<u64> {
    fn push_refs(v: &Val, stack: &mut Vec<u64>) {
        match v {
            Val::Ref(r) => stack.push(*r),
            Val::List(l) => l.iter().for_each(|x| push_refs(x, stack)),
            Val::Typed(_, b) => push_refs(b, stack),
            _ => {}
        }
    }
    let mut seen: HashSet<u64> = HashSet::new();
    let mut stack: Vec<u64> = roots.to_vec();
    while let Some(id) = stack.pop() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(e) = p.ents.get(&id) {
            for (name, params) in &e.parts {
                let used = if CURVE_WRAPS.contains(&name.as_str()) { params.len().min(2) } else { params.len() };
                params[..used].iter().for_each(|v| push_refs(v, &mut stack));
            }
        }
    }
    seen
}

// what of an entity the reader cannot take: the telling part names joined by '+' and the
// stage they come in (None: unknown); None when the reader takes all of it
fn unsupported_kind(e: &Ent) -> Option<(String, Option<u32>)> {
    // from stage 4 a spline of whole quadratic Bezier pieces may be a conic: it is read (and
    // refused there if it is not one)
    if READ_STAGE >= 4 && crate::step_conic::conic_shaped(e) {
        return None;
    }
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
        return None;
    }
    const SUPERTYPES: &[&str] = &["BOUNDED_CURVE", "BOUNDED_SURFACE", "B_SPLINE_CURVE", "B_SPLINE_SURFACE"];
    if bad.iter().any(|b| !SUPERTYPES.contains(&b.0)) {
        bad.retain(|b| !SUPERTYPES.contains(&b.0));
    }
    let name = bad.iter().map(|b| b.0).collect::<Vec<_>>().join("+");
    let st = if bad.iter().any(|b| b.1.is_none()) { None } else { bad.iter().filter_map(|b| b.1).max() };
    Some((name, st))
}

// the first entity reachable from the solids (in file order) that the reader cannot take,
// with a count of every kind it cannot take there; the kinds it cannot take that nothing
// read uses are returned as (kind, count)
pub(crate) fn first_unsupported(p: &P21, used: &HashSet<u64>) -> Result<Vec<(String, usize)>, StepRefusal> {
    let mut first: Option<(u64, String, Option<u32>)> = None;
    let mut counts: Vec<(String, usize)> = Vec::new();
    let mut unused: Vec<(String, usize)> = Vec::new();
    for &id in &p.order {
        let Some((name, st)) = unsupported_kind(&p.ents[&id]) else { continue };
        let list = if used.contains(&id) { &mut counts } else { &mut unused };
        match list.iter_mut().find(|c| c.0 == name) {
            Some(c) => c.1 += 1,
            None => list.push((name.clone(), 1)),
        }
        if first.is_none() && used.contains(&id) {
            first = Some((id, name, st));
        }
    }
    let Some((id, name, st)) = first else { return Ok(unused) };
    let all: Vec<String> = counts.iter().map(|(n, c)| format!("{} x{}", n, c)).collect();
    let why = match st {
        Some(s) => format!("not supported yet ({}); unsupported in the solids: {}", stage_words(s), all.join(", ")),
        None => format!("unknown to the reader; unsupported in the solids: {}", all.join(", ")),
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

// unlike space::unit: None unless the length is over guard.direction.solids and finite.
fn unit3(v: Vec3) -> Option<Vec3> {
    let l = space::len(v);
    if l > num!(guard.direction.solids) && l.is_finite() {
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
        // a spline of several parts is named by those that tell what it is, not by its first
        let telling = |e: &Ent| -> String {
            let some: Vec<&str> = e.parts.iter().map(|p| p.0.as_str()).filter(|n| n.contains("B_SPLINE") && !matches!(*n, "B_SPLINE_CURVE" | "B_SPLINE_SURFACE")).collect();
            if e.parts.len() > 1 && !some.is_empty() { some.join("+") } else { e.name().to_string() }
        };
        let name = self.p.ents.get(&id).map(telling).unwrap_or_default();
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
                if z[0].abs() > 1.0 - num!(angle.parallel.model) && z[1].abs() < num!(angle.parallel.boolean) && z[2].abs() < num!(angle.parallel.boolean) {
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

/// one distinct solid of the file (a part's body), in the frame of its own representation,
/// in mm. Ids as for `StepSolid`. `seams`: EDGE_CURVEs of the file that were seams of
/// whole-turn faces and were joined away (the face keeps its id). `colour` is the colour
/// styled on the solid (or its shell), `face_colours` those styled on single faces (kernel
/// face index, colour), rgb in [0, 1]. `volume` is the reader's own exact volume (mm^3).
/// `angle_unit`: radians per plane-angle unit of its representation (None: not stated or
/// not understood).
#[derive(Clone, Debug)]
pub struct StepPart {
    pub body: Body,
    pub brep: u64,
    pub name: String,
    pub faces: Vec<u64>,
    pub edges: Vec<u64>,
    pub vertices: Vec<u64>,
    pub seams: Vec<u64>,
    pub colour: Option<[f64; 3]>,
    pub face_colours: Vec<(FaceId, [f64; 3])>,
    pub volume: f64,
    pub angle_unit: Option<f64>,
    /// EDGE_CURVEs whose curve is a quadratic B-spline that was read as the conic it is, with
    /// the conic's kind ("ellipse", "hyperbola", "parabola")
    pub spline_conics: Vec<(u64, String)>,
}

/// one node of the placement tree: a use of a product's shape. `name` is the product's name,
/// `occurrence` the name of the use (NEXT_ASSEMBLY_USAGE_OCCURRENCE or MAPPED_ITEM; empty
/// for a root). The placement maps the node's frame into its parent's (a root: into the
/// world): p -> origin + p.x x + p.y y + p.z z. `parts` are indices into `StepTree::parts`
/// held directly by this node, `children` indices into `StepTree::nodes`.
#[derive(Clone, Debug)]
pub struct StepNode {
    pub name: String,
    pub occurrence: String,
    pub origin: Vec3,
    pub x: Vec3,
    pub y: Vec3,
    pub z: Vec3,
    pub parts: Vec<usize>,
    pub children: Vec<usize>,
}

/// the structured reading: every distinct solid once, and the tree of its uses. A part used
/// twice is one `StepPart` under two nodes. `unused`: kinds the reader cannot take that occur
/// only in entities no solid uses (ignored), with their counts.
#[derive(Clone, Debug)]
pub struct StepTree {
    pub parts: Vec<StepPart>,
    pub nodes: Vec<StepNode>,
    pub roots: Vec<usize>,
    pub entities: usize,
    pub uncertainty: f64,
    pub max_gap: f64,
    pub unused: Vec<(String, usize)>,
}

impl StepTree {
    /// every use of every part in world coordinates: (part index, origin, x, y, z), walking
    /// the tree depth first from the roots
    pub fn flatten(&self) -> Vec<(usize, [Vec3; 4])> {
        let mut out = Vec::new();
        for &r in &self.roots {
            self.walk(r, Xf::identity(), 0, &mut out);
        }
        out
    }

    fn walk(&self, n: usize, acc: Xf, depth: usize, out: &mut Vec<(usize, [Vec3; 4])>) {
        if depth > int!(limit.most.step_walk) {
            return;
        }
        let node = &self.nodes[n];
        let here = acc.then(&Xf { o: node.origin, x: node.x, y: node.y, z: node.z });
        for &p in &node.parts {
            out.push((p, [here.o, here.x, here.y, here.z]));
        }
        for &c in &node.children {
            self.walk(c, here, depth + 1, out);
        }
    }

    /// the bodies of `flatten`, moved to their places
    pub fn placed_bodies(&self) -> Vec<Body> {
        self.flatten()
            .iter()
            .filter_map(|(p, f)| {
                let xf = Xf { o: f[0], x: f[1], y: f[2], z: f[3] };
                let b = &self.parts[*p].body;
                if xf.is_identity() {
                    Some(b.clone())
                } else {
                    b.placed(xf.o, xf.x, xf.y, xf.z).ok()
                }
            })
            .collect()
    }
}

struct Loaded {
    parts: Vec<StepPart>,
    // the frames (groups) holding each part, file order
    groups: Vec<Vec<u64>>,
    graph: Graph,
    unused: Vec<(String, usize)>,
    entities: usize,
    uncertainty: f64,
    max_gap: f64,
}

fn load(p: &P21) -> Result<Loaded, StepRefusal> {
    let rd = Rd { p };
    let solid_ids: Vec<u64> =
        p.order.iter().copied().filter(|id| matches!(p.ents[id].name(), "MANIFOLD_SOLID_BREP" | "BREP_WITH_VOIDS") && !p.ents[id].is_complex()).collect();
    if solid_ids.is_empty() {
        return refuse(None, "file", "holds no solid (MANIFOLD_SOLID_BREP or BREP_WITH_VOIDS)");
    }
    let graph = Graph::new(&rd)?;
    let mut groups = Vec::new();
    for &s in &solid_ids {
        let gs = graph.groups_holding(s);
        if gs.is_empty() {
            return rd.bad(s, "is in no shape representation, so its units and place are unknown");
        }
        let mm = graph.units[&gs[0]].mm;
        if gs.iter().any(|g| graph.units[g].mm != mm) {
            return rd.bad(s, "is held by representations with different length units");
        }
        groups.push(gs);
    }
    let used = reachable(p, &solid_ids);
    let unused = first_unsupported(p, &used)?;
    let colours = crate::step_colour::colours(&rd);
    let mut parts = Vec::new();
    let mut max_gap: f64 = 0.0;
    let mut uncertainty = f64::INFINITY;
    for (k, &sid) in solid_ids.iter().enumerate() {
        let gs = &groups[k];
        let u = &graph.units[&gs[0]];
        let unc = gs.iter().map(|g| graph.units[g].uncertainty).fold(f64::INFINITY, f64::min);
        let unc = if unc.is_finite() { unc } else { num!(output.rounding.step_load) };
        uncertainty = uncertainty.min(unc);
        let built = build_solid(&rd, sid, u.mm, u.rad, unc)?;
        if built.gap > unc {
            return rd.bad(sid, &format!("has a vertex {:.3e} mm away from the curve of its edge (the file allows {:.1e})", built.gap, unc));
        }
        if built.body.check().is_err() {
            return rd.bad(sid, "is not a closed solid: an edge is not used exactly once each way, or a loop is open");
        }
        let (gap, volume) = match crate::step_check::check_read(&built.body, unc) {
            Ok(x) => x,
            // an edge that is not on its face is named itself
            Err((Where::Edge(e), t)) => return refuse(Some(built.edges[e]), "EDGE_CURVE", t),
            Err((Where::Face(f), t)) => return refuse(Some(built.faces[f]), "ADVANCED_FACE", t),
            Err((Where::Solid, t)) => return rd.bad(sid, &t),
        };
        max_gap = max_gap.max(gap).max(built.gap);
        // the colour of the solid, else of its outer shell
        let shell = p.ents[&sid].parts[0].1.get(1).and_then(as_ref);
        let colour = colours.get(&sid).or_else(|| shell.and_then(|s| colours.get(&s))).copied();
        let face_colours: Vec<(FaceId, [f64; 3])> =
            built.faces.iter().enumerate().filter_map(|(i, f)| colours.get(f).map(|c| (FaceId(i as u32), *c))).collect();
        parts.push(StepPart {
            body: built.body,
            brep: sid,
            name: built.name,
            faces: built.faces,
            edges: built.edges,
            vertices: built.vertices,
            seams: built.seams,
            colour,
            face_colours,
            volume,
            angle_unit: u.rad,
            spline_conics: built.spline_conics.iter().map(|(e, k)| (*e, k.to_string())).collect(),
        });
    }
    if !uncertainty.is_finite() {
        uncertainty = num!(output.rounding.step_load);
    }
    Ok(Loaded { parts, groups, graph, unused, entities: p.order.len(), uncertainty, max_gap })
}

/// read a STEP file (bytes of the Part 21 text) into kernel bodies, one per solid and
/// placement, in world coordinates. Refused as a whole when anything the solids use cannot
/// be held exactly; the refusal names the entity.
pub fn read_step(bytes: &[u8]) -> Result<StepModel, StepRefusal> {
    let p = parse_text(bytes)?;
    let rd = Rd { p: &p };
    let l = load(&p)?;
    let mut solids = Vec::new();
    for (k, part) in l.parts.iter().enumerate() {
        let mut instance = 0u32;
        for &g in &l.groups[k] {
            for xf in l.graph.world(&rd, part.brep, g)? {
                let placed = if xf.is_identity() {
                    part.body.clone()
                } else {
                    match part.body.placed(xf.o, xf.x, xf.y, xf.z) {
                        Ok(b) => b,
                        Err(_) => return rd.bad(part.brep, "cannot be moved to its place in the assembly"),
                    }
                };
                solids.push(StepSolid {
                    body: placed,
                    brep: part.brep,
                    instance,
                    name: part.name.clone(),
                    faces: part.faces.clone(),
                    edges: part.edges.clone(),
                    vertices: part.vertices.clone(),
                });
                instance += 1;
            }
        }
    }
    Ok(StepModel { solids, entities: l.entities, uncertainty: l.uncertainty, max_gap: l.max_gap })
}

/// read a STEP file keeping its structure: each distinct solid once (`parts`) and the tree
/// of placements (`nodes`, `roots`). Refused exactly when `read_step` refuses.
pub fn read_step_tree(bytes: &[u8]) -> Result<StepTree, StepRefusal> {
    let p = parse_text(bytes)?;
    let rd = Rd { p: &p };
    let l = load(&p)?;
    let g = &l.graph;
    let mut nodes: Vec<StepNode> = Vec::new();
    let mut roots = Vec::new();
    let mut seen_roots: Vec<u64> = Vec::new();
    for &r in &g.reps {
        let grp = g.group_of[&r];
        if g.up.contains_key(&grp) || seen_roots.contains(&grp) {
            continue;
        }
        seen_roots.push(grp);
        if let Some(n) = tree_node(&rd, &l, grp, Xf::identity(), String::new(), 0, &mut nodes)? {
            roots.push(n);
        }
    }
    Ok(StepTree { parts: l.parts, nodes, roots, entities: l.entities, uncertainty: l.uncertainty, max_gap: l.max_gap, unused: l.unused })
}

// the node of a use of frame `grp`; None when no part lies in or below it
fn tree_node(rd: &Rd, l: &Loaded, grp: u64, xf: Xf, occurrence: String, depth: usize, nodes: &mut Vec<StepNode>) -> Result<Option<usize>, StepRefusal> {
    if depth > int!(limit.most.step_walk_up) || nodes.len() > int!(limit.most.step_walk_up_2) {
        return rd.bad(grp, "is in an assembly that is nested too deep or loops");
    }
    let parts: Vec<usize> = (0..l.parts.len()).filter(|&k| l.groups[k].contains(&grp)).collect();
    let mut children = Vec::new();
    if let Some(ds) = l.graph.down.get(&grp) {
        for d in ds {
            if let Some(c) = tree_node(rd, l, d.other, d.xf, d.name.clone(), depth + 1, nodes)? {
                children.push(c);
            }
        }
    }
    if parts.is_empty() && children.is_empty() {
        return Ok(None);
    }
    let name = l.graph.product.get(&grp).cloned().unwrap_or_default();
    nodes.push(StepNode { name, occurrence, origin: xf.o, x: xf.x, y: xf.y, z: xf.z, parts, children });
    Ok(Some(nodes.len() - 1))
}
