// STEP reader: where every solid sits (assemblies, mapped items) and the units of the
// representations that hold solids. Written from ISO 10303-43 (representation_relationship_
// with_transformation, item_defined_transformation, mapped_item) and AP214 (next_assembly_
// usage_occurrence, context_dependent_shape_representation).

use crate::geom::dot3;
use crate::model::Vec3;
use crate::p21::Val;
use crate::step_read::{as_ref, Rd, StepRefusal};
use crate::step_units::{context_units, Units};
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
        if self.is_identity() {
            return *self;
        }
        // the rows of the rotation are the new axes
        let x = [self.x[0], self.y[0], self.z[0]];
        let y = [self.x[1], self.y[1], self.z[1]];
        let z = [self.x[2], self.y[2], self.z[2]];
        let o = [-dot3(self.o, self.x), -dot3(self.o, self.y), -dot3(self.o, self.z)];
        Xf { o, x, y, z }
    }
    /// the origin scaled by k (a placement read in a unit of k mm)
    pub fn scaled(mut self, k: f64) -> Xf {
        if k != 1.0 {
            self.o = [self.o[0] * k, self.o[1] * k, self.o[2] * k];
        }
        self
    }
}

/// one use of a frame inside another: the other frame, the map from the child's frame into
/// the parent's frame, and the name of the use
#[derive(Clone, Debug)]
pub(crate) struct Link {
    pub other: u64,
    pub xf: Xf,
    pub name: String,
}

/// the representations that hold shapes, joined into frames (groups), and the uses of one
/// frame in another
pub(crate) struct Graph {
    /// shape representations in file order
    pub reps: Vec<u64>,
    pub items_of: HashMap<u64, Vec<u64>>,
    /// representation -> its group (the representation that stands for the frame)
    pub group_of: HashMap<u64, u64>,
    /// group -> units of its context(s)
    pub units: HashMap<u64, Units>,
    /// child group -> its uses in parents
    pub up: HashMap<u64, Vec<Link>>,
    /// parent group -> the uses of children in it (file order)
    pub down: HashMap<u64, Vec<Link>>,
    /// group -> the name of the product it is the shape of
    pub product: HashMap<u64, String>,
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

fn text(v: Option<&Val>) -> String {
    match v {
        Some(Val::Str(s)) => s.clone(),
        _ => String::new(),
    }
}

impl Graph {
    pub fn new(rd: &Rd) -> Result<Graph, StepRefusal> {
        let p = rd.p;
        let mut reps: Vec<u64> = Vec::new();
        for &id in &p.order {
            let e = &p.ents[&id];
            if !e.is_complex() && SHAPE_REPS.contains(&e.name()) {
                reps.push(id);
            }
        }
        let mut ctx_units: HashMap<u64, Units> = HashMap::new();
        let mut rep_units: HashMap<u64, Units> = HashMap::new();
        let mut items_of: HashMap<u64, Vec<u64>> = HashMap::new();
        for &r in &reps {
            let (_, rp) = rd.simple(r, SHAPE_REPS)?;
            items_of.insert(r, rd.refs_at(r, rp, 1)?);
            let c = rd.ref_at(r, rp, 2)?;
            let u = match ctx_units.get(&c) {
                Some(u) => *u,
                None => {
                    let u = context_units(rd, c)?;
                    ctx_units.insert(c, u);
                    u
                }
            };
            rep_units.insert(r, u);
        }
        let is_rep = |r: u64| rep_units.contains_key(&r);

        // identity links join representations into one frame
        let mut parent: HashMap<u64, u64> = HashMap::new();
        // links with a transformation: (relationship, rep_1, rep_2, item_1, item_2)
        let mut moved: Vec<(u64, u64, u64, u64, u64)> = Vec::new();
        for &id in &p.order {
            let e = &p.ents[&id];
            let Some(rr) = e.part("REPRESENTATION_RELATIONSHIP").or_else(|| e.part("SHAPE_REPRESENTATION_RELATIONSHIP")) else { continue };
            let r1 = rd.ref_at(id, rr, 2)?;
            let r2 = rd.ref_at(id, rr, 3)?;
            if !is_rep(r1) || !is_rep(r2) {
                continue;
            }
            match e.part("REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION") {
                None => {
                    if rep_units[&r1].mm != rep_units[&r2].mm {
                        return rd.bad(id, "joins two representations with different length units without a transformation");
                    }
                    let (a, b) = (find(&mut parent, r1), find(&mut parent, r2));
                    if a != b {
                        parent.insert(a, b);
                    }
                }
                Some(t) => {
                    let tid = rd.ref_at(id, t, 0)?;
                    let (_, tp) = rd.simple(tid, &["ITEM_DEFINED_TRANSFORMATION"])?;
                    moved.push((id, r1, r2, rd.ref_at(tid, tp, 2)?, rd.ref_at(tid, tp, 3)?));
                }
            }
        }
        let mut group_of: HashMap<u64, u64> = HashMap::new();
        let mut units: HashMap<u64, Units> = HashMap::new();
        for &r in &reps {
            let g = find(&mut parent, r);
            group_of.insert(r, g);
            let u = rep_units[&r];
            match units.get_mut(&g) {
                None => {
                    units.insert(g, u);
                }
                Some(gu) => {
                    gu.uncertainty = gu.uncertainty.min(u.uncertainty);
                    if gu.rad.is_none() {
                        gu.rad = u.rad;
                    }
                }
            }
        }

        // representation <-> product definition, and which relationship is which assembly use
        let mut pds_def: HashMap<u64, u64> = HashMap::new();
        let mut pd_of_rep: HashMap<u64, u64> = HashMap::new();
        for &id in &p.order {
            let e = &p.ents[&id];
            if e.is_complex() || e.name() != "PRODUCT_DEFINITION_SHAPE" {
                continue;
            }
            if let Some(d) = e.parts[0].1.get(2).and_then(as_ref) {
                pds_def.insert(id, d);
            }
        }
        for &id in &p.order {
            let e = &p.ents[&id];
            if e.is_complex() || e.name() != "SHAPE_DEFINITION_REPRESENTATION" {
                continue;
            }
            let ps = &e.parts[0].1;
            if let (Some(d), Some(r)) = (ps.first().and_then(as_ref), ps.get(1).and_then(as_ref)) {
                if let Some(&pd) = pds_def.get(&d) {
                    pd_of_rep.entry(r).or_insert(pd);
                }
            }
        }
        let mut group_of_pd: HashMap<u64, Vec<u64>> = HashMap::new();
        for (&r, &pd) in &pd_of_rep {
            if let Some(&g) = group_of.get(&r) {
                group_of_pd.entry(pd).or_default().push(g);
            }
        }
        // product names of groups
        let mut product: HashMap<u64, String> = HashMap::new();
        for &r in &reps {
            let Some(&pd) = pd_of_rep.get(&r) else { continue };
            let g = group_of[&r];
            if product.contains_key(&g) {
                continue;
            }
            product.insert(g, product_name(rd, pd));
        }
        let mut use_of: HashMap<u64, (u64, u64, String)> = HashMap::new();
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
            let mut name = text(np.get(1));
            if name.is_empty() {
                name = text(np.first());
            }
            use_of.insert(rel, (pa, ch, name));
        }

        let mut up: HashMap<u64, Vec<Link>> = HashMap::new();
        let mut down: HashMap<u64, Vec<Link>> = HashMap::new();
        let mut add = |child: u64, par: u64, xf: Xf, name: String| {
            up.entry(child).or_default().push(Link { other: par, xf, name: name.clone() });
            down.entry(par).or_default().push(Link { other: child, xf, name });
        };
        for &(rel, r1, r2, i1, i2) in &moved {
            let (g1, g2) = (group_of[&r1], group_of[&r2]);
            // item_1 is a placement in rep_1, item_2 in rep_2, each in its own unit
            let f1 = rd.frame(i1)?.scaled(units[&g1].mm);
            let f2 = rd.frame(i2)?.scaled(units[&g2].mm);
            let m = f2.then(&f1.inverse());
            let mut child_is_1 = true;
            let mut name = String::new();
            if let Some((pa, ch, n)) = use_of.get(&rel) {
                name = n.clone();
                let pg = group_of_pd.get(pa).cloned().unwrap_or_default();
                let cg = group_of_pd.get(ch).cloned().unwrap_or_default();
                if pg.contains(&g1) && cg.contains(&g2) && !cg.contains(&g1) {
                    child_is_1 = false;
                }
            }
            if child_is_1 {
                add(g1, g2, m, name);
            } else {
                add(g2, g1, m.inverse(), name);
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
                let mapped = rd.ref_at(map, mp, 1)?;
                if !is_rep(mapped) {
                    return rd.bad(map, "maps something that is not a shape representation");
                }
                let (gc, gp) = (group_of[&mapped], group_of[&r]);
                let origin = rd.frame(rd.ref_at(map, mp, 0)?)?.scaled(units[&gc].mm);
                let tf = rd.frame(target)?.scaled(units[&gp].mm);
                add(gc, gp, tf.then(&origin.inverse()), text(ip.first()));
            }
        }
        Ok(Graph { reps, items_of, group_of, units, up, down, product })
    }

    /// the groups whose representations hold the item `s`, in file order
    pub fn groups_holding(&self, s: u64) -> Vec<u64> {
        let mut gs = Vec::new();
        for &r in &self.reps {
            if self.items_of[&r].contains(&s) {
                let g = self.group_of[&r];
                if !gs.contains(&g) {
                    gs.push(g);
                }
            }
        }
        gs
    }

    /// every world placement of a frame: one per path up to a root
    pub fn world(&self, rd: &Rd, s: u64, g: u64) -> Result<Vec<Xf>, StepRefusal> {
        let mut out = Vec::new();
        self.walk_up(rd, s, g, Xf::identity(), 0, &mut out)?;
        Ok(out)
    }

    fn walk_up(&self, rd: &Rd, s: u64, g: u64, acc: Xf, depth: usize, out: &mut Vec<Xf>) -> Result<(), StepRefusal> {
        if depth > int!(limit.most.step_walk_up) || out.len() > int!(limit.most.step_walk_up_2) {
            return rd.bad(s, "sits in an assembly that is nested too deep or loops");
        }
        match self.up.get(&g) {
            None => {
                out.push(acc);
                Ok(())
            }
            Some(ps) => {
                for l in ps {
                    self.walk_up(rd, s, l.other, l.xf.then(&acc), depth + 1, out)?;
                }
                Ok(())
            }
        }
    }
}

// the name of the product of a product definition (its PRODUCT name, else its id)
fn product_name(rd: &Rd, pd: u64) -> String {
    let get = |id: u64, k: usize| -> Option<u64> { rd.p.ents.get(&id).and_then(|e| e.parts[0].1.get(k)).and_then(as_ref) };
    let Some(pdf) = get(pd, 2) else { return String::new() };
    let Some(prod) = get(pdf, 2) else { return String::new() };
    let Some(e) = rd.p.ents.get(&prod) else { return String::new() };
    let ps = &e.parts[0].1;
    let n = text(ps.get(1));
    if n.is_empty() {
        text(ps.first())
    } else {
        n
    }
}
