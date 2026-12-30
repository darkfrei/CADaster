// the numbers of a drawn section: its area, the middle of its area and its bounding box, from the
// lines that draw it (poly with arcs, rect, circle); and the lines moved to another origin.
use crate::pairs::{normalize, tokens, Ctx};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

/// one closed outline: a circle, or corners each with the bulge of the side that starts there
/// (the tangent of a quarter of the turn of its arc, above 0 counter-clockwise; 0: straight)
enum Loop {
    Circle([f64; 2], f64),
    Path(Vec<([f64; 2], f64)>),
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Numbers {
    /// mm2
    pub area: f64,
    pub centroid: [f64; 2],
    pub lo: [f64; 2],
    pub hi: [f64; 2],
}

fn read(line: &str) -> Result<Loop, String> {
    let ctx = Ctx { height: 1.0, part: None, selected: vec![], inside: true, fillet_tolerance: None };
    let pos = normalize(line, &ctx)?.ok_or(format!("{line}: this draws nothing"))?.pos;
    let mut w = pos.split_whitespace();
    let word = w.next().unwrap_or("");
    let v: Vec<f64> = w.map(|x| x.replace(',', ".").parse().ok().filter(|x: &f64| x.is_finite()).ok_or(format!("{x} is not a number"))).collect::<Result<_, _>>()?;
    Ok(match (word, v.len()) {
        ("circle", 3) => Loop::Circle([v[0], v[1]], v[2]),
        ("rect", 4) => Loop::Path(vec![([v[0], v[1]], 0.0), ([v[2], v[1]], 0.0), ([v[2], v[3]], 0.0), ([v[0], v[3]], 0.0)]),
        ("poly", n) if n % 2 == 0 => Loop::Path(v.chunks(2).map(|c| ([c[0], c[1]], 0.0)).collect()),
        ("polyarc", n) if n % 3 == 0 => Loop::Path(v.chunks(3).map(|c| ([c[0], c[1]], c[2])).collect()),
        _ => return Err(format!("{word}: a section is drawn with poly, rect and circle")),
    })
}

impl Loop {
    // the area, the area times its middle, and the box
    fn numbers(&self) -> Numbers {
        let mut n = Numbers { area: 0.0, centroid: [0.0; 2], lo: [f64::MAX; 2], hi: [f64::MIN; 2] };
        let mut reach = |p: [f64; 2]| {
            for k in 0..2 {
                n.lo[k] = n.lo[k].min(p[k]);
                n.hi[k] = n.hi[k].max(p[k]);
            }
        };
        let (mut area, mut first) = (0.0, [0.0; 2]);
        match self {
            Loop::Circle(c, r) => {
                area = PI * r * r;
                first = c.map(|x| x * area);
                reach([c[0] - r, c[1] - r]);
                reach([c[0] + r, c[1] + r]);
            }
            Loop::Path(p) => {
                for (i, &(a, bulge)) in p.iter().enumerate() {
                    let b = p[(i + 1) % p.len()].0;
                    let tri = (a[0] * b[1] - b[0] * a[1]) / 2.0;
                    area += tri;
                    (0..2).for_each(|k| first[k] += tri * (a[k] + b[k]) / 3.0);
                    reach(a);
                    if bulge == 0.0 {
                        continue;
                    }
                    // the piece between the chord and the arc
                    let (turn, side) = (4.0 * bulge.abs().atan(), bulge.signum());
                    let chord = (b[0] - a[0]).hypot(b[1] - a[1]);
                    let r = chord / 2.0 / (turn / 2.0).sin();
                    // to the left of the way from a to b, times the side the arc turns to
                    let left = [-(b[1] - a[1]) / chord * side, (b[0] - a[0]) / chord * side];
                    let far = r * (turn / 2.0).cos();
                    let c = [0, 1].map(|k| (a[k] + b[k]) / 2.0 + left[k] * far);
                    let cap = r * r / 2.0 * (turn - turn.sin());
                    let out = 4.0 * r * (turn / 2.0).sin().powi(3) / (3.0 * (turn - turn.sin()));
                    area += side * cap;
                    (0..2).for_each(|k| first[k] += side * cap * (c[k] - left[k] * out));
                    // the arc may reach farther than its ends: right, up, left, down of its centre
                    let start = (a[1] - c[1]).atan2(a[0] - c[0]);
                    for q in 0..4 {
                        let at = q as f64 * FRAC_PI_2;
                        if (side * (at - start)).rem_euclid(TAU) < turn {
                            reach([c[0] + r * at.cos(), c[1] + r * at.sin()]);
                        }
                    }
                }
            }
        }
        (n.area, n.centroid) = (area.abs(), first.map(|x| x * area.signum()));
        n
    }
}

/// the numbers of a section: the largest outline is the outside, the others are openings
pub(crate) fn numbers(lines: &[String]) -> Result<Numbers, String> {
    let mut all: Vec<Numbers> = lines.iter().map(|l| read(l).map(|l| l.numbers())).collect::<Result<_, _>>()?;
    all.sort_by(|a, b| b.area.total_cmp(&a.area));
    let (out, holes) = all.split_first().ok_or("the section has no outline")?;
    let area = out.area - holes.iter().map(|h| h.area).sum::<f64>();
    if !(area.is_finite() && area > 0.0) {
        return Err(String::from("the section has no area"));
    }
    let centroid = [0, 1].map(|k| (out.centroid[k] - holes.iter().map(|h| h.centroid[k]).sum::<f64>()) / area);
    Ok(Numbers { area, centroid, ..*out })
}

/// where the origin of a bar lies in its section
pub(crate) const ORIGINS: &[&str] = &["centroid", "box_corner", "box_center"];

pub(crate) fn origin(n: &Numbers, word: &str) -> [f64; 2] {
    match word {
        "box_corner" => n.lo,
        "box_center" | "box_centre" => [0, 1].map(|k| (n.lo[k] + n.hi[k]) / 2.0),
        _ => n.centroid,
    }
}

/// a drawing line moved by -o, its numbers written with nine decimals at most
pub(crate) fn moved(line: &str, o: [f64; 2]) -> String {
    let (mut out, mut at, mut free) = (vec![], 0, false);
    for w in tokens(line) {
        let Ok(x) = w.parse::<f64>() else {
            // the number after radius or diameter is a length, not a place
            (at, free) = (0, matches!(w.as_str(), "radius" | "diameter"));
            out.push(w);
            continue;
        };
        let x = if free { x } else { x - o[at % 2] };
        at += 1;
        out.push(format!("{}", (x * num!(output.rounding.addons_moved)).round() / num!(output.rounding.addons_moved) + 0.0));
    }
    out.join(" ")
}
