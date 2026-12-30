// the mirror image of a part is measured before it is handed on. The steps make the body, the mirror turns the finished body over: so the
// image has the volume, the area and the faces of the body before, its triangles enclose as much, and it stands where the image of that
// body stands. Each of these is measured on the new body itself. When one differs the mirror is refused with the two numbers and the part
// stays as it was.
//
//   WHY   a body that is made of steps is made again for its image. A step whose place was read in the wrong one of the two
//         (before the mirror, after it) gives a sound, closed, WRONG body, and every check of a single body lets it pass
use super::*;
use cadaster_kernel::Body;

type Mirror = Option<([f64; 3], [f64; 3])>;

/// what the part was before its mirror is changed
pub(super) struct Before {
    /// the body its steps make, without a mirror
    body: Body,
    /// how much of it the triangles that are shown enclose, when they are the triangles of this body
    shown: Option<f64>,
    /// `body` is the whole part but for the mirror
    whole: bool,
}

/// the volume that triangles enclose
pub(crate) fn enclosed(points: &[[f64; 3]], triangles: &[[u32; 3]]) -> f64 {
    use cadaster_kernel::space::{cross, dot, sub};
    let c = points.first().copied().unwrap_or_default();
    triangles.iter().map(|t| t.map(|i| sub(points[i as usize], c))).map(|[p, q, r]| dot(p, cross(q, r))).sum::<f64>() / 6.0
}

impl Doc {
    /// mirrors the body in a plane of its own coordinates, or takes the mirror away
    pub fn set_mirror(&mut self, plane: Option<([f64; 3], [f64; 3])>) -> Result<(), String> {
        self.cancel_preview();
        let was = self.mirror;
        // (steps of an older full file: the body that is there read their places in the mirror of now)
        for s in self.steps.iter_mut().skip(1).filter(|s| s.seen.is_none()) {
            s.seen = Some(was);
        }
        let before = self.before_mirror();
        self.mirror = plane;
        let made = self.rebuild().and_then(|()| before.map_or(Ok(()), |b| self.image_proved(&b).map_err(|e| refused(&self.name, plane, &e))));
        if let Err(e) = made {
            self.mirror = was;
            let _ = self.rebuild();
            return Err(e);
        }
        self.history.push(match plane {
            Some((p, n)) => format!("mirror at {} normal {}", p.map(|v| format!("{v}")).join(" "), n.map(|v| format!("{v}")).join(" ")),
            None => String::from("mirror off"),
        });
        Ok(())
    }

    /// `set_mirror` with every place of the steps read in the new mirror (the fault this file guards against)
    #[cfg(test)]
    pub(crate) fn set_mirror_wrong(&mut self, plane: ([f64; 3], [f64; 3])) -> Result<(), String> {
        let before = self.before_mirror().ok_or("no body")?;
        let was = (self.steps.clone(), self.mirror);
        self.steps.iter_mut().for_each(|s| s.seen = Some(Some(plane)));
        self.mirror = Some(plane);
        let made = self.rebuild().and_then(|()| self.image_proved(&before).map_err(|e| refused(&self.name, self.mirror, &e)));
        if made.is_err() {
            (self.steps, self.mirror) = was;
            self.rebuild()?;
        }
        made
    }

    // nothing but the steps and the mirror makes this body
    fn alone(&self) -> bool {
        self.combined.is_empty() && self.tools.is_empty() && self.drills.is_empty() && self.body_count() == 1
    }

    /// None: there is no body yet
    pub(super) fn before_mirror(&self) -> Option<Before> {
        let p = self.part.as_ref()?;
        if self.alone() && self.mirror.is_none() {
            return Some(Before { body: p.solid.clone(), shown: Some(enclosed(&p.points, &p.triangles)), whole: true });
        }
        // (the body of the steps of a gear has no teeth)
        self.own_body(self.steps.len()).ok().map(|b| Before { body: b.0, shown: None, whole: self.gear.is_none() })
    }

    /// is the part, made again with the mirror it has now, what it was before but for that mirror
    pub(super) fn image_proved(&self, was: &Before) -> Result<(), String> {
        let Some(p) = &self.part else { return Ok(()) };
        if !(was.whole && self.alone()) {
            // others cut it after the mirror: the body of its own steps knows nothing of a mirror
            return same_body(&was.body, &self.own_body(self.steps.len())?.0);
        }
        match self.mirror {
            Some((at, n)) => same_body(&was.body.mirrored(at, n).map_err(model::why)?, &p.solid)?,
            None => same_body(&was.body, &p.solid)?,
        }
        // the triangles: as near to the body as those before
        let (v, now) = (was.body.volume(), enclosed(&p.points, &p.triangles));
        match was.shown {
            Some(had) if !((now - had).abs() <= num!(relative.result_check.fillet_proven) * v.abs()) && v.is_finite() => Err(format!("its triangles enclose {now:.3} mm3, those of the body before the mirror {had:.3}")),
            _ => Ok(()),
        }
    }
}

// volume, area, number of faces and box of both, each measured
fn same_body(want: &Body, is: &Body) -> Result<(), String> {
    if want.faces.len() != is.faces.len() {
        return Err(format!("the image has {} faces, the body before the mirror {}", is.faces.len(), want.faces.len()));
    }
    let measures = [("volume", "mm3", want.volume_measured(), is.volume_measured()), ("area", "mm2", want.area_measured(), is.area_measured())];
    for (what, unit, a, b) in measures {
        // (a body read from a file may have a face that cannot be measured, before and after)
        let (Ok(a), Ok(b)) = (a, b) else { continue };
        if !((a.value - b.value).abs() <= num!(relative.result_check.model_proved) * a.value.abs() + a.error + b.error) {
            return Err(format!("the {what} of the image is {:.3} {unit}, that of the body before the mirror {:.3}", b.value, a.value));
        }
    }
    if let (Ok((a, far)), Ok((b, more))) = (cadaster_kernel::extent(want), cadaster_kernel::extent(is)) {
        let off = a.iter().flatten().zip(b.iter().flatten()).map(|(x, y)| (x - y).abs()).fold(0.0, f64::max);
        if !(off <= num!(length.contact.boolean) + far + more) {
            return Err(format!("the image ends up to {off:.3} mm beside where the image of the body before the mirror ends"));
        }
    }
    Ok(())
}

/// the plane of a mirror, a point and its normal of any length, or none
pub(super) fn refused(name: &str, plane: Mirror, why: &str) -> String {
    match plane {
        Some(_) => format!("{name} is not mirrored: {why}. That is a fault of the program, and a wrong body is not handed on. Nothing is changed"),
        None => format!("the mirror of {name} is not taken off: {why}. That is a fault of the program, and a wrong body is not handed on. Nothing is changed"),
    }
}
