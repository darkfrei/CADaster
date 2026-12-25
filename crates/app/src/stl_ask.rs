// THE TWO SETTINGS OF THE STL EXPORT (0.0.91): stl.deviation_mm, how far a facet may lie from the true surface, and
// stl.angle_deg, how far two neighbouring facets along a curved direction may turn against each other. The nets (rings and
// columns that follow the shape) are those of before and come first: the two numbers only say how fine they are, and they need
// not be met exactly.
//
// The meshers take ONE distance per body, so the angle is said as a distance: on the tightest curve of the body, of the
// radius r, facets that turn by the angle lie r (1 - cos(angle / 2)) from the circle. The smaller of the two counts, but
// never less than a fifth of the deviation: one tiny rounding must not make the whole body fine.
use crate::doc::{Doc, Print};
use crate::settings::Settings;
use crate::stl::Options;
use cadaster_kernel::{Outline, Side, Surface};

/// the starting value of the old name stl.chord_mm: every settings file written up to 0.0.90 holds it
const OLD_START: f64 = 0.01;

/// stl.deviation_mm; an older file or script that names another distance than the old starting value under stl.chord_mm
/// is obeyed as long as stl.deviation_mm is as it starts
pub(crate) fn deviation(set: &Settings) -> f64 {
    let old = set.n("stl.chord_mm");
    let start = Settings::all().find(|s| s.0 == "stl.deviation_mm").map_or("", |s| s.1);
    let v = if old > 0.0 && old != OLD_START && set.s("stl.deviation_mm") == start { old } else { set.n("stl.deviation_mm") };
    v.max(1e-4)
}

fn within(deviation: f64, angle_deg: f64, radius: f64) -> f64 {
    if !(angle_deg > 0.0 && radius.is_finite()) {
        return deviation;
    }
    (radius * (1.0 - (angle_deg.min(90.0).to_radians() / 2.0).cos())).clamp(deviation / 5.0, deviation)
}

// the smallest radius of an arc of the section
fn tightest(o: &Outline) -> f64 {
    match o {
        Outline::Circle { radius, .. } => *radius,
        Outline::Path(_) => f64::INFINITY,
        Outline::Bent { start, sides } => {
            let mut from = *start;
            let mut least = f64::INFINITY;
            for s in sides {
                match s {
                    Side::Line(to) => from = *to,
                    Side::Arc { to, center, .. } => {
                        least = least.min((from[0] - center[0]).hypot(from[1] - center[1]));
                        from = *to;
                    }
                    // a curve of a sketch: its tightest bend, found among 33 places and then between the neighbours of the best one
                    Side::Curve(c) => {
                        let bend = |t: f64| c.curvature(t.clamp(0.0, 1.0)).abs();
                        let best = (0..=32).map(|k| k as f64 / 32.0).max_by(|a, b| bend(*a).total_cmp(&bend(*b))).unwrap_or(0.0);
                        let (mut lo, mut hi) = (best - 1.0 / 32.0, best + 1.0 / 32.0);
                        for _ in 0..40 {
                            let (p, q) = (lo + 0.382 * (hi - lo), lo + 0.618 * (hi - lo));
                            if bend(p) >= bend(q) { hi = q } else { lo = p }
                        }
                        let most = bend(best).max(bend(0.5 * (lo + hi)));
                        if most > 1e-12 {
                            least = least.min(1.0 / most);
                        }
                        from = c.end();
                    }
                }
            }
            least
        }
    }
}

/// the options for one part: the distance that holds both numbers on its curves, and for a vase that names no edge an
/// eightieth of its size as the longest side (the two numbers decide below that)
pub(crate) fn asked(d: &Doc, o: &Options) -> Options {
    let mut out = Options { without: o.without.clone(), ..*o };
    if let Some(k) = &d.vase {
        if let Ok(section) = k.outline() {
            let laws = k.laws();
            let foot = laws.radius.first().map_or(0.0, |p| p[1]);
            let wide = if foot > 0.0 { laws.radius.iter().map(|p| p[1] / foot).fold(1.0, f64::max) } else { 1.0 };
            out.chord = within(o.chord, o.angle, tightest(&section) * wide);
            if o.edge <= 0.0 {
                // (a coarser deviation than the starting one lets the longest side grow with it, or it would not make the file smaller)
                let e: f64 = 0.0125 * laws.height.max(2.0 * cadaster_kernel::reach(&section) * wide) * (o.chord / 0.1).max(1.0).sqrt();
                out.edge = laws.wall.map_or(e, |w| e.min(3.0 * w.thickness)).max(1e-3);
            }
        }
        return out;
    }
    let radius = d.part.as_ref().map_or(f64::INFINITY, |p| {
        p.solid.faces.iter().filter_map(|f| match &f.surface {
            Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } | Surface::Cone { radius, .. } => Some(*radius),
            Surface::Torus { minor, .. } => Some(*minor),
            _ => None,
        }).filter(|r| *r > 0.0).fold(f64::INFINITY, f64::min)
    });
    out.chord = within(o.chord, o.angle, radius);
    // (a printed thread of a fine pitch needs its own distance)
    if let Some(Print::Screw { pitch, .. } | Print::Nut { pitch, .. }) = d.print {
        if o.threads && d.untouched() {
            out.chord = out.chord.min(pitch / 40.0);
        }
    }
    out
}

/// what is said of a file that was written: its size, and a warning above stl.warn_mb
pub(crate) fn size_said(bytes: u64, set: &Settings) -> (String, String) {
    let size = crate::export_said::bytes(bytes);
    let most = set.n("stl.warn_mb");
    let warning = if most > 0.0 && bytes as f64 > most * 1e6 { format!("   ! the file is {size}, more than stl.warn_mb {most}: a larger stl.deviation_mm or stl.angle_deg makes it smaller") } else { String::new() };
    (size, warning)
}
