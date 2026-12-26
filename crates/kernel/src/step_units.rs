// STEP reader: units of a representation context (ISO 10303-41 named_unit, si_unit,
// conversion_based_unit). Lengths are converted into millimetres, plane angles into radians.

use crate::p21::Val;
use crate::step_read::{as_f64, as_list, as_ref, Rd, StepRefusal};

/// the units of one context
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Units {
    /// millimetres per length unit of the file
    pub mm: f64,
    /// radians per plane-angle unit; None when the context states none or one not understood
    pub rad: Option<f64>,
    /// the length uncertainty in mm (infinite when none is stated)
    pub uncertainty: f64,
}

fn si_prefix(p: &str) -> Option<f64> {
    Some(match p {
        "EXA" => 1e18,
        "PETA" => 1e15,
        "TERA" => 1e12,
        "GIGA" => 1e9,
        "MEGA" => 1e6,
        "KILO" => 1e3,
        "HECTO" => 1e2,
        "DECA" => 1e1,
        "DECI" => 1e-1,
        "CENTI" => 1e-2,
        "MILLI" => 1e-3,
        "MICRO" => 1e-6,
        "NANO" => 1e-9,
        "PICO" => 1e-12,
        "FEMTO" => 1e-15,
        "ATTO" => 1e-18,
        _ => return None,
    })
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Length,
    Angle,
}

// the size of a unit: millimetres (length) or radians (angle); None when not understood
fn unit_size(rd: &Rd, id: u64, kind: Kind, depth: usize) -> Option<f64> {
    if depth > int!(limit.most.step_colour_below) {
        return None;
    }
    let e = rd.p.ents.get(&id)?;
    if let Some(si) = e.part("SI_UNIT") {
        let pre = match si.first()? {
            Val::Unset => 1.0,
            Val::Enum(p) => si_prefix(p)?,
            _ => return None,
        };
        let name = match si.get(1)? {
            Val::Enum(n) => n.as_str(),
            _ => return None,
        };
        // the exact value of a prefix times 1000 for metres: 1e-3 * 1000 is 1 exactly
        return match (kind, name) {
            (Kind::Length, "METRE") => Some(if pre == 1e-3 { 1.0 } else { pre * 1000.0 }),
            (Kind::Angle, "RADIAN") => Some(pre),
            _ => None,
        };
    }
    if let Some(cb) = e.part("CONVERSION_BASED_UNIT") {
        // CONVERSION_BASED_UNIT(name, conversion_factor): a measure with unit
        let m = as_ref(cb.get(1)?)?;
        let me = rd.p.ents.get(&m)?;
        let params = me.part("LENGTH_MEASURE_WITH_UNIT").filter(|p| p.len() == 2).or_else(|| me.part("PLANE_ANGLE_MEASURE_WITH_UNIT").filter(|p| p.len() == 2)).or_else(|| me.part("MEASURE_WITH_UNIT"))?;
        let value = as_f64(params.first()?)?;
        let base = unit_size(rd, as_ref(params.get(1)?)?, kind, depth + 1)?;
        let v = value * base;
        return if v.is_finite() && v > 0.0 { Some(v) } else { None };
    }
    None
}

/// the units of the context `c`. A length unit that is not understood refuses; an angle unit
/// that is not understood is kept as None (refused only where an angle is read).
pub(crate) fn context_units(rd: &Rd, c: u64) -> Result<Units, StepRefusal> {
    let e = rd.ent(c)?;
    let Some(units) = e.part("GLOBAL_UNIT_ASSIGNED_CONTEXT") else {
        return rd.bad(c, "states no units (GLOBAL_UNIT_ASSIGNED_CONTEXT)");
    };
    let Some(list) = units.first().and_then(as_list) else { return rd.bad(c, "units are not a list") };
    let mut mm = None;
    let mut rad = None;
    for u in list {
        let Some(uid) = as_ref(u) else { continue };
        let ue = rd.ent(uid)?;
        if ue.has("LENGTH_UNIT") {
            match unit_size(rd, uid, Kind::Length, 0) {
                Some(v) => mm = Some(v),
                None => {
                    return Err(StepRefusal {
                        entity: Some(uid),
                        kind: "LENGTH_UNIT".to_string(),
                        text: "a length unit the reader does not understand (SI metre with a prefix and units converted from it are read)".to_string(),
                    })
                }
            }
        } else if ue.has("PLANE_ANGLE_UNIT") {
            rad = unit_size(rd, uid, Kind::Angle, 0);
        }
    }
    let Some(mm) = mm else { return rd.bad(c, "states no length unit") };
    let mut unc = f64::INFINITY;
    if let Some(u) = e.part("GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT") {
        if let Some(list) = u.first().and_then(as_list) {
            for v in list {
                let Some(uid) = as_ref(v) else { continue };
                let (_, up) = rd.simple(uid, &["UNCERTAINTY_MEASURE_WITH_UNIT"])?;
                let x = rd.f64_at(uid, up, 0)?;
                let is_length = matches!(up.first(), Some(Val::Typed(n, _)) if n == "LENGTH_MEASURE");
                if !is_length || x <= 0.0 {
                    continue;
                }
                // the uncertainty's own unit; the context's when it cannot be read
                let k = up.get(1).and_then(as_ref).and_then(|r| unit_size(rd, r, Kind::Length, 0)).unwrap_or(mm);
                unc = unc.min(x * k);
            }
        }
    }
    Ok(Units { mm, rad, uncertainty: unc })
}
