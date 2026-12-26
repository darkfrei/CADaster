// questions about a vase that a person asks before a hole is placed (0.0.91): the radius at a height, and the lean of the
// INNER wall. Both are read from the triangles of the vase itself (without its later steps and cuts), in its own coordinates.
use super::Kept;
use crate::app::App;
use crate::doc::short;
use std::sync::Arc;

type V3 = [f64; 3];

/// the triangles of the vase alone: corners, normal, and whether the wall there faces the axis (the inside)
fn walls(k: &Kept, quality: [f64; 2]) -> Result<Vec<([V3; 3], V3, bool)>, String> {
    let built = super::build(k, quality)?;
    Ok(walls_of(&built.read.part.body))
}

/// the same of the body itself
fn walls_of(body: &cadaster_kernel::Body) -> Vec<([V3; 3], V3, bool)> {
    let mesh = body.mesh(num!(mesh.chord.addons_walls));
    mesh.triangles.iter().filter_map(|t| {
        let p = t.map(|i| mesh.points[i as usize]);
        let (a, b) = ([0, 1, 2].map(|i| p[1][i] - p[0][i]), [0, 1, 2].map(|i| p[2][i] - p[0][i]));
        let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if len < num!(length.zero_edge.solids_way) {
            return None;
        }
        let n = n.map(|x| x / len);
        let mid = [0, 1].map(|i| (p[0][i] + p[1][i] + p[2][i]) / 3.0);
        Some((p, n, n[0] * mid[0] + n[1] * mid[1] < 0.0))
    }).collect()
}

/// ", the inside at most 24.10 degrees inwards at the height 80.0 mm"; None: no inner wall
pub(crate) fn inner_lean(k: &Kept, quality: [f64; 2]) -> Option<String> {
    if k.wall <= 0.0 {
        return None;
    }
    let mut worst = (0.0f64, false, 0.0f64);
    for (p, n, inside) in walls(k, quality).ok()? {
        // (floor, rim and the flat ends are no walls)
        if !inside || n[2].abs() > num!(angle.limit.addons_inner_lean) {
            continue;
        }
        // the normal of the inside points to the axis: looking up there, the wall goes inwards as it rises
        let deg = n[2].abs().asin().to_degrees();
        if deg > worst.0 {
            worst = (deg, n[2] < 0.0, (p[0][2] + p[1][2] + p[2][2]) / 3.0);
        }
    }
    Some(if worst.0 < num!(output.rounding.addons_inner_lean) { String::from("the inside wall is upright") } else { format!("the inside wall at most {:.1} degrees {} at the height {:.1} mm (by its triangles)", worst.0, if worst.1 { "outwards" } else { "inwards" }, worst.2) })
}

/// smallest and largest distance from the axis of the section at the height z, outside and inside
fn section(k: &Kept, all: Vec<([V3; 3], V3, bool)>, z: f64) -> [Option<[f64; 2]>; 2] {
    // (at the very ends the plane lies in the flat faces)
    let z = z.clamp(num!(length.margin.addons_section), k.height - num!(length.margin.addons_section));
    let mut out: [Option<[f64; 2]>; 2] = [None, None];
    for (p, n, inside) in all {
        if n[2].abs() > num!(angle.limit.addons_inner_lean) {
            continue;
        }
        let cut: Vec<[f64; 2]> = (0..3).filter_map(|i| {
            let (a, b) = (p[i], p[(i + 1) % 3]);
            ((a[2] - z) * (b[2] - z) < 0.0 || a[2] == z).then(|| {
                let t = if a[2] == z { 0.0 } else { (z - a[2]) / (b[2] - a[2]) };
                [0, 1].map(|j| a[j] + t * (b[j] - a[j]))
            })
        }).collect();
        if cut.len() < 2 {
            continue;
        }
        // the far end of the piece, and its nearest point to the axis
        let (a, b) = (cut[0], cut[1]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let t = (-(a[0] * d[0] + a[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(num!(guard.division.spline))).clamp(0.0, 1.0);
        let near = (a[0] + t * d[0]).hypot(a[1] + t * d[1]);
        let far = a[0].hypot(a[1]).max(b[0].hypot(b[1]));
        let slot = &mut out[inside as usize];
        *slot = Some(slot.map_or([near, far], |s| [s[0].min(near), s[1].max(far)]));
    }
    out
}

fn span(r: [f64; 2]) -> String {
    let [a, b] = r.map(|x| (x * 100.0).round() / 100.0);
    if b - a < num!(output.rounding.addons_span) { format!("{} mm", short(b)) } else { format!("{} to {} mm", short(a), short(b)) }
}

/// `measure radius at <height> [row <vase>]`
pub(crate) fn radius(app: &App, args: &[String]) -> Result<String, String> {
    const HOW: &str = "it is: measure radius at 50 row \"Vase.1\" (the height in mm above the foot; without row: the active part)";
    let at = args.iter().position(|a| a == "at").and_then(|i| args.get(i + 1)).or(args.first()).and_then(|a| a.replace(',', ".").parse::<f64>().ok()).filter(|z| z.is_finite()).ok_or(format!("measure radius: the height is missing; {HOW}"))?;
    let named = args.iter().position(|a| a == "row").map(|i| args.get(i + 1).map(|n| n.trim_matches('"').to_string()).ok_or(format!("measure radius: the name is missing; {HOW}")));
    let i = match named {
        Some(n) => app.project.find(&n?)?,
        None if app.project.has_part() => app.project.part,
        None => return Err(format!("measure radius: no part is active; {HOW}")),
    };
    let name = app.project.nodes[i].name.clone();
    let k: &Arc<Kept> = super::kept_at(&app.project, i).ok_or(format!("measure radius: {name} is no vase (vase.make makes one)"))?;
    if !(0.0..=k.height).contains(&at) {
        return Err(format!("measure radius: {name} is {} mm high: the height is from 0 to that", short(k.height)));
    }
    // (two spirals: the body of the part, they are not united again)
    let all = match k.counter {
        Some(_) => walls_of(&super::built_at(&app.project, i, k)?.read.part.body),
        None => walls(k, app.project.quality)?,
    };
    let [outside, inside] = section(k, all, at);
    let outside = outside.ok_or(format!("measure radius: {name} has no wall at this height"))?;
    let inside = match inside {
        Some(r) => format!("; inside {}", span(r)),
        None if k.wall > 0.0 => String::from("; inside: the floor (no hollow at this height)"),
        None => String::new(),
    };
    Ok(format!("{name} at the height {} mm: the wall lies from the axis: outside {}{inside}", short(at), span(outside)))
}
