// STEP reader: where every solid sits (assemblies, mapped items) and the units of the
// representations that hold solids. Written from ISO 10303-43 (representation_relationship_
// with_transformation, item_defined_transformation, mapped_item) and AP214 (next_assembly_
// usage_occurrence, context_dependent_shape_representation).

use crate::geom::dot3;
use crate::model::Vec3;
use crate::p21::Val;
use crate::step_read::{as_list, as_ref, Rd, StepRefusal};
use std::collections::HashMap;

/// a rigid placement: a point p goes to o + p0 x + p1 y + p2 z (x, y, z unit, square,
/// right-handed)
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Xf {
    pub o: Vec3,
    pub x: Vec3,
    pub y: Vec3,
    pub z: Vec3,
}

impl Xf {
    pub fn identity() -> Xf {
        Xf { o: [0.0; 3], x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0] }
    }
    pub fn is_identity(&self) -> bool {
        *self == Xf::identity()
    }
    fn dir(&self, p: Vec3) -> Vec3 {
        std::array::from_fn(|i| p[0] * self.x[i] + p[1] * self.y[i] + p[2] * self.z[i])
    }
    fn pt(&self, p: Vec3) -> Vec3 {
        let d = self.dir(p);
        std::array::from_fn(|i| self.o[i] + d[i])
    }
    /// first `b`, then `self`
    pub fn then(&self, b: &Xf) -> Xf {
        if b.is_identity() {
            return *self;
        }
        if self.is_identity() {
            return *b;
        }
        Xf { o: self.pt(b.o), x: self.dir(b.x), y: self.dir(b.y), z: self.dir(b.z) }
    }
    pub fn inverse(&self) -> Xf {
        // the rows of the rotation are the new axes
        let x = [self.x[0], self.y[0], self.z[0]];
        let y = [self.x[1], self.y[1], self.z[1]];
        let z = [self.x[2], self.y[2], self.z[2]];
        let o = [-dot3(self.o, self.x), -dot3(self.o, self.y), -dot3(self.o, self.z)];
        Xf { o, x, y, z }
    }
}

/// every place of one solid (world placements) and the length uncertainty of its context
pub(crate) struct Placed {
    pub world: Vec<Xf>,
    pub uncertainty: f64,
}

const SHAPE_REPS: &[&str] = &["SHAPE_REPRESENTATION", "ADVANCED_BREP_SHAPE_REPRESENTATION"];

fn find(parent: &mut HashMap<u64, u64>, x: u64) -> u64 {
    let mut r = x;
    while let Some(&p) = parent.get(&r) {
        if p == r {
            break;
        }
        r = p;
    }
    parent.insert(x, r);
    r
}

/// the places of the given solids. A solid in no shape representation is refused.
pub(crate) fn placements(rd: &Rd, solids: &[u64]) -> Result<HashMap<u64, Placed>, StepRefusal> {
    let p = rd.p;
    // shape representations: their items and their context
    let mut reps: Vec<u64> = Vec::new();
    for &id in &p.order {
        let e = &p.ents[&id];
        if !e.is_complex() && SHAPE_REPS.contains(&e.name()) {
            reps.push(id);
        }
    }
    let mut ctx_unc: HashMap<u64, f64> = HashMap::new();
    let mut items_of: HashMap<u64, Vec<u64>> = HashMap::new();
    for &r in &reps {
        let (_, rp) = rd.simple(r, SHAPE_REPS)?;
        items_of.insert(r, rd.refs_at(r, rp, 1)?);
        let c = rd.ref_at(r, rp, 2)?;
        if !ctx_unc.contains_key(&c) {
            let u = context(rd, c)?;
            ctx_unc.insert(c, u);
        }
    }
    let rep_unc = |r: u64| -> f64 {
        p.ents[&r].parts[0].1.get(2).and_then(as_ref).and_then(|c| ctx_unc.get(&c).copied()).unwrap_or(f64::INFINITY)
    };

    // identity links join representations into one frame
    let mut parent: HashMap<u64, u64> = HashMap::new();
    // links with a transformation: (relationship, rep_1, rep_2, map from rep_1 to rep_2)
    let mut moved: Vec<(u64, u64, u64, Xf)> = Vec::new();
    for &id in &p.order {
        let e = &p.ents[&id];
        let Some(rr) = e.part("REPRESENTATION_RELATIONSHIP").or_else(|| e.part("SHAPE_REPRESENTATION_RELATIONSHIP")) else { continue };
        let r1 = rd.ref_at(id, rr, 2)?;
        let r2 = rd.ref_at(id, rr, 3)?;
        if !reps.contains(&r1) || !reps.contains(&r2) {
            continue;
        }
        match e.part("REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION") {
            None => {
                let (a, b) = (find(&mut parent, r1), find(&mut parent, r2));
                if a != b {
                    parent.insert(a, b);
                }
            }
            Some(t) => {
                let tid = rd.ref_at(id, t, 0)?;
                let (_, tp) = rd.simple(tid, &["ITEM_DEFINED_TRANSFORMATION"])?;
                let f1 = rd.frame(rd.ref_at(tid, tp, 2)?)?;
                let f2 = rd.frame(rd.ref_at(tid, tp, 3)?)?;
                moved.push((id, r1, r2, f2.then(&f1.inverse())));
            }
        }
    }
    let mut group = |r: u64| find(&mut parent, r);

    // which representation belongs to which product definition, and which relationship is
    // which assembly use (parent, child)
    let mut rep_of_pd: HashMap<u64, Vec<u64>> = HashMap::new();
    let mut pds_def: HashMap<u64, u64> = HashMap::new();
    for &id in &p.order {
        let e = &p.ents[&id];
        if e.is_complex() {
            continue;
        }
        let ps = &e.parts[0].1;
        match e.name() {
            "PRODUCT_DEFINITION_SHAPE" => {
                if let Some(d) = ps.get(2).and_then(as_ref) {
                    pds_def.insert(id, d);
                }
            }
            "SHAPE_DEFINITION_REPRESENTATION" => {
                if let (Some(d), Some(r)) = (ps.first().and_then(as_ref), ps.get(1).and_then(as_ref)) {
                    rep_of_pd.entry(d).or_default().push(r);
                }
            }
            _ => {}
        }
    }
    let mut use_of: HashMap<u64, (u64, u64)> = HashMap::new();
    for &id in &p.order {
        let e = &p.ents[&id];
        if e.is_complex() || e.name() != "CONTEXT_DEPENDENT_SHAPE_REPRESENTATION" {
            continue;
        }
        let ps = &e.parts[0].1;
        let (Some(rel), Some(pds)) = (ps.first().and_then(as_ref), ps.get(1).and_then(as_ref)) else { continue };
        let Some(&nauo) = pds_def.get(&pds) else { continue };
        let ne = &p.ents[&nauo];
        if ne.is_complex() || ne.name() != "NEXT_ASSEMBLY_USAGE_OCCURRENCE" {
            continue;
        }
        let np = &ne.parts[0].1;
        let (Some(pa), Some(ch)) = (np.get(3).and_then(as_ref), np.get(4).and_then(as_ref)) else { continue };
        use_of.insert(rel, (pa, ch));
    }
    let rep_groups_of_pd = |pd: u64, group: &mut dyn FnMut(u64) -> u64| -> Vec<u64> {
        let mut out = Vec::new();
        for &pds in pds_def.iter().filter(|(_, &d)| d == pd).map(|(k, _)| k) {
            if let Some(rs) = rep_of_pd.get(&pds) {
                for &r in rs {
                    if reps.contains(&r) {
                        out.push(group(r));
                    }
                }
            }
        }
        out
    };

    // child group -> (parent group, map from child to parent)
    let mut up: HashMap<u64, Vec<(u64, Xf)>> = HashMap::new();
    for &(rel, r1, r2, m) in &moved {
        let (g1, g2) = (group(r1), group(r2));
        let mut child_is_1 = true;
        if let Some(&(pa, ch)) = use_of.get(&rel) {
            let pg = rep_groups_of_pd(pa, &mut group);
            let cg = rep_groups_of_pd(ch, &mut group);
            if pg.contains(&g1) && cg.contains(&g2) && !cg.contains(&g1) {
                child_is_1 = false;
            }
        }
        if child_is_1 {
            up.entry(g1).or_default().push((g2, m));
        } else {
            up.entry(g2).or_default().push((g1, m.inverse()));
        }
    }
    // mapped items: the mapped representation placed into the one that holds the item
    for &r in &reps {
        for &it in &items_of[&r] {
            let e = rd.ent(it)?;
            if e.is_complex() || e.name() != "MAPPED_ITEM" {
                continue;
            }
            let ip = &e.parts[0].1;
            let map = rd.ref_at(it, ip, 1)?;
            let target = rd.ref_at(it, ip, 2)?;
            let (_, mp) = rd.simple(map, &["REPRESENTATION_MAP"])?;
            let origin = rd.frame(rd.ref_at(map, mp, 0)?)?;
            let mapped = rd.ref_at(map, mp, 1)?;
            if !reps.contains(&mapped) {
                return rd.bad(map, "maps something that is not a shape representation");
            }
            let tf = rd.frame(target)?;
            let (gc, gp) = (group(mapped), group(r));
            up.entry(gc).or_default().push((gp, tf.then(&origin.inverse())));
        }
    }

    let mut out = HashMap::new();
    for &s in solids {
        let mut gs: Vec<u64> = Vec::new();
        let mut unc = f64::INFINITY;
        for &r in &reps {
            if items_of[&r].contains(&s) {
                unc = unc.min(rep_unc(r));
                let g = group(r);
                if !gs.contains(&g) {
                    gs.push(g);
                }
            }
        }
        if gs.is_empty() {
            return rd.bad(s, "is in no shape representation, so its units and place are unknown");
        }
        let mut world = Vec::new();
        for g in gs {
            walk_up(rd, s, g, Xf::identity(), &up, 0, &mut world)?;
        }
        let unc = if unc.is_finite() { unc } else { 1e-7 };
        out.insert(s, Placed { world, uncertainty: unc });
    }
    Ok(out)
}

fn walk_up(rd: &Rd, s: u64, g: u64, acc: Xf, up: &HashMap<u64, Vec<(u64, Xf)>>, depth: usize, out: &mut Vec<Xf>) -> Result<(), StepRefusal> {
    if depth > 32 || out.len() > 100_000 {
        return rd.bad(s, "sits in an assembly that is nested too deep or loops");
    }
    match up.get(&g) {
        None => {
            out.push(acc);
            Ok(())
        }
        Some(ps) => {
            for &(pg, m) in ps {
                walk_up(rd, s, pg, m.then(&acc), up, depth + 1, out)?;
            }
            Ok(())
        }
    }
}

// the units of a representation context: length must be mm (conversion is not done yet);
// returns the length uncertainty it states (infinite if none)
fn context(rd: &Rd, c: u64) -> Result<f64, StepRefusal> {
    let e = rd.ent(c)?;
    let Some(units) = e.part("GLOBAL_UNIT_ASSIGNED_CONTEXT") else {
        return rd.bad(c, "states no units (GLOBAL_UNIT_ASSIGNED_CONTEXT)");
    };
    let Some(list) = units.first().and_then(as_list) else { return rd.bad(c, "units are not a list") };
    let mut length_ok = false;
    for u in list {
        let Some(uid) = as_ref(u) else { continue };
        let ue = rd.ent(uid)?;
        if !ue.has("LENGTH_UNIT") {
            continue;
        }
        let si = ue.part("SI_UNIT");
        let mm = matches!(si.map(|v| v.as_slice()), Some([Val::Enum(pre), Val::Enum(n)]) if pre == "MILLI" && n == "METRE");
        if !mm {
            return refuse_unit(uid);
        }
        length_ok = true;
    }
    if !length_ok {
        return rd.bad(c, "states no length unit");
    }
    let mut unc = f64::INFINITY;
    if let Some(u) = e.part("GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT") {
        if let Some(list) = u.first().and_then(as_list) {
            for v in list {
                let Some(uid) = as_ref(v) else { continue };
                let (_, up) = rd.simple(uid, &["UNCERTAINTY_MEASURE_WITH_UNIT"])?;
                let x = rd.f64_at(uid, up, 0)?;
                let is_length = matches!(up.first(), Some(Val::Typed(n, _)) if n == "LENGTH_MEASURE");
                if is_length && x > 0.0 {
                    unc = unc.min(x);
                }
            }
        }
    }
    Ok(unc)
}

fn refuse_unit(uid: u64) -> Result<f64, StepRefusal> {
    Err(StepRefusal {
        entity: Some(uid),
        kind: "LENGTH_UNIT".to_string(),
        text: "the length unit is not millimetre; other units are refused for now (no conversion)".to_string(),
    })
}

