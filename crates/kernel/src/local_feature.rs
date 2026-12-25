// pocket, boss and holes by the local boolean, for what the direct code refuses: the tool is
// built as a body of its own and cut out of (or joined to) the part

use crate::boolean::Combine;
use crate::drill::{add3, scale3, square_to, unit3};
use crate::geom::cross3;
use crate::fillet::Look;
use crate::local::{change_by, Change, Source};
use crate::model::*;
use crate::outline::{Outline, Side};
use crate::prism::prism;
use crate::refusal::Refusal;
use crate::region::flat_of;
use crate::revolve::revolve;
use crate::taper::tapered;
use crate::validate::check_path;

// the outline seen from below (y turned)
fn turned(o: &Outline) -> Outline {
    let t = |p: [f64; 2]| [p[0], -p[1]];
    match o {
        Outline::Circle { center, radius } => Outline::Circle { center: t(*center), radius: *radius },
        Outline::Path(p) => Outline::Path(p.iter().map(|q| t(*q)).collect()),
        Outline::Bent { start, sides } => Outline::Bent {
            start: t(*start),
            sides: sides
                .iter()
                .map(|s| match s {
                    Side::Line(p) => Side::Line(t(*p)),
                    Side::Arc { to, center, ccw } => Side::Arc { to: t(*to), center: t(*center), ccw: !ccw },
                    Side::Curve(c) => Side::Curve(c.mapped(|p| t(p))),
                })
                .collect(),
        },
    }
}

impl Body {
    /// `boss` / `pocket` by the local boolean. The far end is face 0 of the tool: it must be
    /// there in the result (a pocket has a floor, a boss a cap)
    pub(crate) fn feature_local(&mut self, look: Look, face: FaceId, o: &Outline, len: f64, draft_deg: f64, add: bool) -> Result<FaceId, Refusal> {
        let f = self.faces.get(face.0 as usize).ok_or(Refusal::NoSuchFace)?;
        let (z0, s) = flat_of(f).ok_or(Refusal::Unsupported)?;
        check_path(o)?;
        self.check_outline(f, o)?;
        // a draft that widens is only offered where the direct code can prove it free
        if draft_deg < 0.0 {
            return Err(Refusal::Unsupported);
        }
        let up = if add { s > 0.0 } else { s < 0.0 };
        let x = [1.0, 0.0, 0.0];
        let tool = if up {
            tapered(o, len, draft_deg)?.placed([0.0, 0.0, z0], x, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])?
        } else {
            tapered(&turned(o), len, draft_deg)?.placed([0.0, 0.0, z0], x, [0.0, -1.0, 0.0], [0.0, 0.0, -1.0])?
        };
        let c = change_by(look, self, &tool, if add { Combine::Fuse } else { Combine::Cut }).map_err(|s| s.refusal)?;
        let far = c.faces.iter().position(|s| *s == Source::Tool(0)).ok_or(if add { Refusal::Unsupported } else { Refusal::TooDeep })?;
        *self = c.body;
        Ok(FaceId(far as u32))
    }

    /// `bore` by the local boolean; `pts`: the tidied profile. Answers the number of walls.
    pub(crate) fn bore_local(&mut self, look: Look, origin: Vec3, dir: Vec3, pts: &[[f64; 2]]) -> Result<usize, Refusal> {
        let big = dir.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let z = unit3(scale3(dir, 1.0 / big));
        let x = square_to(z);
        let y = cross3(z, x);
        let t0 = pts[0][0];
        let tool = if let [a, b] = pts {
            if a[1] == b[1] { Some(prism(&Outline::Circle { center: [0.0; 2], radius: a[1] }, &[], b[0] - a[0])?) } else { None }
        } else {
            None
        };
        let tool = match tool {
            Some(t) => t,
            None => {
                let mut p = vec![[0.0, 0.0]];
                p.extend(pts.iter().map(|q| [q[1], q[0] - t0]));
                p.push([0.0, pts[pts.len() - 1][0] - t0]);
                revolve(&p)?
            }
        };
        let tool = tool.placed(add3(origin, scale3(z, t0)), x, y, z)?;
        let c = change_by(look, self, &tool, Combine::Cut).map_err(|s| s.refusal)?;
        // a room without an opening is not a hole
        if c.body.shell_groups().len() > self.shell_groups().len() {
            return Err(Refusal::Unsupported);
        }
        if !c.faces.iter().any(|s| matches!(s, Source::Tool(_))) {
            // nothing met (or only touched)
            return Ok(0);
        }
        // (a cut whose round wall lies in the air altogether still is one)
        let n = walls(&c, &tool).max(1);
        *self = c.body;
        Ok(n)
    }
}

// how many separate stretches of wall the tool left
fn walls(c: &Change, tool: &Body) -> usize {
    let made: Vec<usize> = (0..c.faces.len()).filter(|&i| matches!(c.faces[i], Source::Tool(_))).collect();
    let mut left = made.clone();
    let mut n = 0;
    while let Some(first) = left.pop() {
        let mut todo = vec![first];
        let mut round = false;
        while let Some(i) = todo.pop() {
            if let Source::Tool(j) = c.faces[i] {
                round |= !matches!(tool.faces[j as usize].surface, Surface::Plane { .. });
            }
            let edges = |i: usize| {
                let f = &c.body.faces[i];
                std::iter::once(&f.outer).chain(f.inner.iter()).flatten().map(|x| x.0 .0).collect::<std::collections::HashSet<u32>>()
            };
            let mine = edges(i);
            let (near, rest): (Vec<usize>, Vec<usize>) = left.iter().partition(|&&k| !edges(k).is_disjoint(&mine));
            left = rest;
            todo.extend(near);
        }
        n += round as usize;
    }
    n
}
