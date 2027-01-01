// `text "Abc" height 10 ...`: a text in the open sketch, in the stroke font of the program (stroke_font.rs). What is drawn are the outlines
// of its strokes (kernel outline_offset.rs), segments and arcs that can be pulled straight or with a draft; or only its middle lines.
//
// As `offset` the text is found once and WRITTEN INTO THE LINE behind `as`, with what it came from (the letters, sizes, place): ordinary
// elements after that. A file is the same when a letter of the font is drawn in another way later.
use super::sketch_offset::bulge;
use super::*;
use crate::pairs::{self, Norm};
use crate::stroke_font::{laid, Pen};
use cadaster_kernel::{self as kernel, Beside, Drawn2, Loop2, OuterCorner, Outline, Side};

type P2 = [f64; 2];

const EXAMPLE: &str = "text \"Hello\" height 10   or   text \"M8 x 1\" at 5 12 height 8 stroke 1.2 spacing 1 align center angle 90   (in the open sketch; height: of a capital letter; stroke: how wide the strokes are, an eighth of the height when left out; spacing: between two letters; at: where the line it stands on begins, or its middle or end by align; \\n begins a new line; form lines: only the middle lines)";

fn wrong(why: &str) -> String {
    format!("text: {why}. It is: {EXAMPLE}")
}
fn cannot(why: &str) -> String {
    format!("text: {why}")
}

pub(crate) fn is_text(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("text")
}

/// such a line in the pair form: it goes through as it is, `Project::text_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

struct Ask {
    text: String,
    at: P2,
    height: f64,
    stroke: Option<f64>,
    gap: Option<f64>,
    align: Option<&'static str>,
    angle: f64,
    lines: Option<bool>,
    made: Vec<String>,
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let number = |i: usize| w.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite());
    let text = w.get(1).filter(|t| t.len() > 2 && t.starts_with('"') && t.ends_with('"')).ok_or_else(|| wrong("the text comes first, in double quotes"))?;
    let mut a = Ask { text: text[1..text.len() - 1].to_string(), at: [0.0; 2], height: 10.0, stroke: None, gap: None, align: None, angle: 0.0, lines: None, made: vec![] };
    let mut i = 2;
    while let Some(word) = w.get(i) {
        i += 1;
        let next = w.get(i).map(String::as_str).unwrap_or("");
        let above = |what: &str| number(i).filter(|v| *v > 0.0).ok_or_else(|| wrong(&format!("{what} needs a size in mm above 0")));
        match word.as_str() {
            "at" => {
                a.at = [number(i), number(i + 1)].map(|v| v.unwrap_or(f64::NAN));
                if a.at.iter().any(|v| v.is_nan()) {
                    return Err(wrong("at needs a point: x y"));
                }
                i += 1;
            }
            "height" => a.height = above("height")?,
            "stroke" => a.stroke = Some(above("stroke")?),
            "spacing" => a.gap = Some(number(i).ok_or_else(|| wrong("spacing needs a size in mm"))?),
            "angle" => a.angle = number(i).ok_or_else(|| wrong("angle needs degrees"))?,
            "align" => a.align = Some(match next { "left" => "left", "center" => "center", "right" => "right", _ => return Err(wrong("align is left, center or right")) }),
            "form" => a.lines = Some(match next { "outline" => false, "lines" => true, _ => return Err(wrong("form is outline or lines")) }),
            "as" => {
                while let Some(kind @ ("curves" | "circle")) = w.get(i).map(String::as_str) {
                    let from = i + 1;
                    i = from;
                    while number(i).is_some() {
                        i += 1;
                    }
                    a.made.push(format!("{kind} {}", w[from..i].join(" ")));
                }
                if a.made.is_empty() || i != w.len() {
                    return Err(wrong("behind as stand the elements that were found, the last thing of the line"));
                }
                continue;
            }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        }
        i += 1;
    }
    Ok(a)
}

// the elements as the line keeps them, with more digits than a drawing by hand needs: strokes that run on smoothly stay so
fn written(start: P2, sides: &[Side], closed: bool) -> String {
    let short = |x: f64| { let y = (x * 1e10).round() / 1e10; format!("{}", if y == 0.0 { 0.0 } else { y }) };
    let two = |p: &P2| format!("{} {}", short(p[0]), short(p[1]));
    let mut s = format!("curves {} {}", u8::from(closed), two(&start));
    let mut p = start;
    for x in sides {
        p = match x {
            Side::Line(q) => { s += &format!(" 1 {}", two(q)); *q }
            Side::Arc { to, center, ccw } => { s += &format!(" 2 {} {:.12}", two(to), bulge(p, *to, *center, *ccw)); *to }
            Side::Curve(c) => c.end(),
        };
    }
    s
}
fn loop_text(l: &Loop2) -> String {
    match &l.outline {
        Outline::Circle { center, radius } => format!("circle {:.10} {:.10} {:.10}", center[0], center[1], radius),
        Outline::Path(p) => written(p[0], &p[1..].iter().chain([&p[0]]).map(|q| Side::Line(*q)).collect::<Vec<_>>(), true),
        Outline::Bent { start, sides } => written(*start, sides, true),
    }
}

fn turned(d: &Drawn2, by: P2, deg: f64, at: P2) -> Drawn2 {
    let (s, c) = if deg == 90.0 { (1.0, 0.0) } else { deg.to_radians().sin_cos() };
    let p = |q: P2| { let q = [q[0] + by[0], q[1] + by[1]]; [q[0] * c - q[1] * s + at[0], q[0] * s + q[1] * c + at[1]] };
    Drawn2 { start: p(d.start), closed: d.closed, sides: d.sides.iter().map(|x| match x {
        Side::Line(q) => Side::Line(p(*q)),
        Side::Arc { to, center, ccw } => Side::Arc { to: p(*to), center: p(*center), ccw: *ccw },
        x => x.clone(),
    }).collect() }
}

impl Project {
    pub(super) fn text_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        if !a.made.is_empty() {
            return Ok((cmd.trim().to_string(), vec![]));
        }
        let mut said = vec![];
        let stroke = a.stroke.unwrap_or(a.height * self.text_stroke);
        if a.stroke.is_none() {
            said.push(format!("stroke {}", crate::doc::short(stroke)));
        }
        let gap = a.gap.unwrap_or(a.height * self.text_gap);
        if a.gap.is_none() {
            said.push(format!("spacing {}", crate::doc::short(gap)));
        }
        let all = laid(&a.text.replace("\\n", "\n"), &Pen { height: a.height, stroke, gap }).map_err(|m| cannot(&format!("the font of the program has no {}; it has: {}", m.iter().map(|c| format!("{c}")).collect::<Vec<_>>().join(" "), crate::stroke_font::letters().iter().collect::<String>())))?;
        let mut strokes: Vec<Drawn2> = vec![];
        for (line, wide) in &all {
            let left = match a.align { Some("center") => -wide / 2.0, Some("right") => -wide, _ => 0.0 };
            strokes.extend(line.iter().map(|s| turned(s, [left, 0.0], a.angle, a.at)));
        }
        if strokes.is_empty() {
            return Err(wrong("there is no letter in it"));
        }
        let wide = all.iter().map(|l| l.1).fold(0.0, f64::max);
        let made: Vec<String> = if a.lines == Some(true) {
            strokes.iter().filter(|s| !s.sides.is_empty()).map(|d| written(d.start, &d.sides, d.closed)).collect()
        } else {
            let o = kernel::offset_lines(&strokes, stroke / 2.0, Beside::Around, OuterCorner::Round).map_err(|e| cannot(&format!("the outlines cannot be made: {}. Make the strokes a little wider or narrower", e.text)))?;
            o.closed.iter().map(loop_text).collect()
        };
        if made.is_empty() {
            return Err(cannot("nothing is left to draw (form lines draws no dots)"));
        }
        said.push(format!("{} mm long", crate::doc::short(wide)));
        let more = format!("{}{}{}", a.align.map_or(String::new(), |x| format!(" align {x}")), if a.angle != 0.0 { format!(" angle {}", a.angle) } else { String::new() }, if a.lines == Some(true) { " form lines" } else { "" });
        Ok((format!("text \"{}\" at {} {} height {} stroke {stroke} spacing {gap}{more} as {}", a.text.replace("\r", "").replace('\n', "\\n"), a.at[0], a.at[1], a.height, made.join(" ")), said))
    }

    pub(super) fn text_run(&mut self, cmd: &str) -> Result<String, String> {
        let a = ask(&self.text_form(cmd)?.0)?;
        // (with no sketch open the text begins one on XY, as every drawing does)
        let new = if self.sketch_open() { None } else { Some(self.apply("sketch xy")?) };
        match self.draw_made(&a.made, false) {
            Ok(said) => Ok(format!("text \"{}\", {} high, {} outlines: {said}{}", a.text, crate::doc::short(a.height), a.made.len(), new.map_or(String::new(), |n| format!(" ({n})")))),
            Err(e) => {
                if new.is_some() {
                    self.nodes.pop();
                    self.open = NONE;
                }
                Err(cannot(&e))
            }
        }
    }
}

/// the sketch commands that draw these outlines side by side with their arcs, and nothing else (`region_sketch` draws whole circles)
pub(super) fn as_they_are(outer: &crate::model::Outline, holes: &[crate::model::Outline]) -> Vec<String> {
    use crate::{model::Outline as O, regions::Piece};
    std::iter::once(outer).chain(holes).map(|o| match o {
        O::Circle(c, r) => format!("circle at {} {} radius {r}", c[0], c[1]),
        O::Path(p) => format!("poly points {}", p.iter().map(|q| format!("{} {}", q[0], q[1])).collect::<Vec<_>>().join(" ")),
        O::Bent(w) => {
            let from = w.first().map_or([0.0; 2], |p| p.start());
            let mut s = format!("curves 1 {} {}", from[0], from[1]);
            for (i, p) in w.iter().enumerate() {
                let to = if i + 1 == w.len() { from } else { p.end() };
                s += &match p {
                    Piece::Seg(..) => format!(" 1 {} {}", to[0], to[1]),
                    Piece::Arc { ccw, sweep, .. } => format!(" 2 {} {} {}", to[0], to[1], (sweep.abs() / 4.0).tan() * if *ccw { 1.0 } else { -1.0 }),
                    // (a curve that is no arc: its own command stands for it, and this way is not taken)
                    Piece::Curve(_) => return String::from("curves"),
                };
            }
            s
        }
    }).collect()
}

/// the strokes of one letter as flat pieces in a cell this wide, a capital as high as `high`; a letter that the font does not have is a box
pub(crate) fn in_cell(c: char, wide: f64, high: f64) -> Vec<[P2; 2]> {
    let mut all = laid(&c.to_string(), &Pen { height: high, stroke: 0.0, gap: 0.0 }).unwrap_or_default();
    if all.is_empty() {
        let p = [[0.0, 0.0], [0.0, high], [wide, high], [wide, 0.0]];
        return (0..4).map(|i| [p[i], p[(i + 1) % 4]]).collect();
    }
    let Some((strokes, w)) = all.pop() else { return vec![] };
    // (wide letters are pressed together, narrow ones stand in the middle)
    let k = if w > wide { wide / w } else { 1.0 };
    let left = (wide - w * k) / 2.0;
    pieces(&strokes, 1.0).into_iter().map(|s| s.map(|p| [p[0] * k + left, p[1]])).collect()
}

/// a line of text as flat pieces, a capital as high as `high`, standing on y = 0 from x = 0; and how wide it is. A letter the
/// font does not have is a "?"
pub(crate) fn lines_of(text: &str, high: f64) -> (Vec<[P2; 2]>, f64) {
    let pen = Pen { height: high, stroke: 0.0, gap: 0.25 * high };
    let all = laid(text, &pen).or_else(|missing| laid(&text.chars().map(|c| if missing.contains(&c) { '?' } else { c }).collect::<String>(), &pen));
    all.ok().and_then(|mut v| v.pop()).map_or((vec![], 0.0), |(strokes, wide)| (pieces(&strokes, 0.1 * high), wide))
}

/// `dot`: how long the piece is that stands for a stroke of one point
fn pieces(strokes: &[Drawn2], dot: f64) -> Vec<[P2; 2]> {
    let mut out = vec![];
    for s in strokes {
        let mut p = s.start;
        if s.sides.is_empty() {
            out.push([p, [p[0] + dot, p[1]]]);
        }
        for x in &s.sides {
            match x {
                Side::Line(q) => out.push([std::mem::replace(&mut p, *q), *q]),
                Side::Arc { to, center: c, ccw } => {
                    let ang = |q: P2| (q[1] - c[1]).atan2(q[0] - c[0]);
                    let r = (p[0] - c[0]).hypot(p[1] - c[1]);
                    let t = if *ccw { (ang(*to) - ang(p)).rem_euclid(std::f64::consts::TAU) } else { -(ang(p) - ang(*to)).rem_euclid(std::f64::consts::TAU) };
                    let from = ang(p);
                    let n = 6;
                    let at = |i: usize| { let a = from + t * i as f64 / n as f64; [c[0] + r * a.cos(), c[1] + r * a.sin()] };
                    out.extend((0..n).map(|i| [at(i), at(i + 1)]));
                    p = *to;
                }
                Side::Curve(_) => {}
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "sketch_text_tests.rs"]
mod tests;
