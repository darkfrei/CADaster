// the commands of curves in a sketch, as name value pairs: spline, ellipse, parabola, conic, and the sides `spline`, `ellipse`, `parabola`,
// `conic` of poly. They become the inner texts `curves` and `spline` of doc_curves.rs; the mathematics is in curves.rs.
use crate::curves::{conic, Ellipse, Parabola, Spacing};
use crate::pairs::{aux_flag, given_or, num_text, only_one, parse, refuse, value, Form, Norm, Out, Pairs, NO, REST};
use crate::regions::Piece;
use cadaster_kernel::Span;

type P2 = [f64; 2];

/// the words that make a line of poly one with curves
pub(crate) const SIDES: [&str; 4] = ["spline", "ellipse", "parabola", "conic"];

/// how far a point may lie beside the ellipse it is said to lie on (mm): numbers with six decimals pass
#[allow(dead_code)] const FIT: f64 = crate::pairs::ARC_FIT;

const SPLINE: Form = Form {
    cmd: "spline",
    example: "spline points 0 0 10 6 25 4 40 12   or with directions at its ends   spline points 0 0 20 8 40 0 start_angle 90 end_angle -90   or   spline points 0 0 30 0 30 20 closed",
    names: &[("points", REST), ("point", 2), ("control", REST), ("start_angle", 1), ("end_angle", 1), ("start_along", 1), ("end_along", 1), ("closed", 0), ("spacing", 1), ("aux", 0), ("centre", 0)],
    repeat: &["point", "points"],
    text: &["spacing"],
};
const ELLIPSE: Form = Form {
    cmd: "ellipse",
    example: "ellipse at 0 0 radii 20 8   or turned   ellipse at 0 0 radii 20 8 angle 30   or an arc of it, counter-clockwise   ellipse at 0 0 radii 20 8 from_angle 0 to_angle 90",
    names: &[("at", 2), ("radii", 2), ("angle", 1), ("from_angle", 1), ("to_angle", 1), ("aux", 0), ("centre", 0)],
    repeat: NO,
    text: NO,
};
const PARABOLA: Form = Form {
    cmd: "parabola",
    example: "parabola vertex 0 0 focus 0 3 height 200   or one half   parabola vertex 0 0 focus 0 3 height 200 half right   or   parabola through 0 5 10 0 20 5 angle 90",
    names: &[("vertex", 2), ("focus", 2), ("height", 1), ("half", 1), ("from", 1), ("to", 1), ("through", REST), ("angle", 1), ("aux", 0), ("centre", 0)],
    repeat: &["through"],
    text: &["half"],
};
const CONIC: Form = Form {
    cmd: "conic",
    example: "conic from 0 0 to 30 0 apex 15 20 rho 0.4   (apex: where the tangents of both ends meet; rho 0.5 a parabola, less an ellipse, more a hyperbola)",
    names: &[("from", 2), ("to", 2), ("apex", 2), ("rho", 1), ("aux", 0), ("centre", 0)],
    repeat: NO,
    text: NO,
};
const POLY: Form = Form {
    cmd: "poly",
    example: "poly points 0 0 30 0 spline 34 6 28 14 30 20 smooth start points 0 20   or   poly points 0 0 20 0 parabola 0 20 apex 20 20   or   poly points 10 0 ellipse -10 0 around 0 0 radii 10 6 left",
    names: &[
        ("points", REST), ("point", 2), ("arc", 2), ("around", 2), ("left", 0), ("right", 0), ("spline", REST), ("start_angle", 1), ("end_angle", 1), ("smooth", 1), ("spacing", 1),
        ("ellipse", 2), ("radii", 2), ("angle", 1), ("parabola", 2), ("conic", 2), ("apex", 2), ("rho", 1), ("aux", 0), ("centre", 0),
    ],
    repeat: &["points", "point", "arc", "around", "left", "right", "spline", "start_angle", "end_angle", "smooth", "spacing", "ellipse", "radii", "angle", "parabola", "conic", "apex", "rho"],
    text: &["smooth", "spacing"],
};

fn pair(v: &[String]) -> P2 {
    [value(&v[0]), value(&v[1])]
}

fn spacing(f: &Form, word: Option<&str>) -> Result<Spacing, String> {
    match word {
        None | Some("chord") => Ok(Spacing::Chord),
        Some("centripetal") => Ok(Spacing::Centripetal),
        Some(w) => Err(refuse(f, &format!("spacing is chord or centripetal, not {w}"))),
    }
}

/// spans that follow each other as the text of doc_curves.rs
fn text(closed: bool, spans: &[Span]) -> String {
    let mut s = format!("curves {} {} {}", closed as u8, num_text(spans[0].p[0][0]), num_text(spans[0].p[0][1]));
    spans.iter().for_each(|c| s += &side_text(c));
    s
}

fn side_text(c: &Span) -> String {
    let n = |p: P2| format!("{} {}", num_text(p[0]), num_text(p[1]));
    match c.degree {
        1 => format!(" 1 {}", n(c.p[1])),
        2 => format!(" 3 {} {} {}", n(c.p[1]), num_text(c.w[1] / (c.w[0] * c.w[2]).sqrt()), n(c.p[2])),
        _ => format!(" 4 {} {} {}", n(c.p[1]), n(c.p[2]), n(c.p[3])),
    }
}

/// the command that draws just this span
pub(crate) fn span_command(c: &Span) -> String {
    let n = |p: P2| format!("{} {}", num_text(p[0]), num_text(p[1]));
    match c.degree {
        1 => format!("line from {} to {}", n(c.p[0]), n(c.p[1])),
        2 => {
            let w = c.w[1] / (c.w[0] * c.w[2]).sqrt();
            format!("conic from {} to {} apex {} rho {}", n(c.p[0]), n(c.p[2]), n(c.p[1]), num_text(w / (1.0 + w)))
        }
        _ => format!("spline control {} {} {} {}", n(c.p[0]), n(c.p[1]), n(c.p[2]), n(c.p[3])),
    }
}

/// spline, ellipse, parabola, conic
pub(crate) fn normalize(cmd: &str, args: &[String]) -> Result<Norm, String> {
    match cmd {
        "spline" => spline(args),
        "ellipse" => ellipse(args),
        "parabola" => parabola(args),
        _ => one_conic(args),
    }
}

fn spline(args: &[String]) -> Result<Norm, String> {
    let f = &SPLINE;
    // `start_along line 3` is the same as `start_along 3`
    let args: Vec<String> = args.iter().enumerate().filter(|(i, a)| !(*a == "line" && *i > 0 && ["start_along", "end_along"].contains(&args[i - 1].as_str()))).map(|a| a.1.clone()).collect();
    let p = parse(f, &args)?;
    let mut o = Out::new();
    if let Some(v) = p.get("control") {
        if p.items.iter().any(|i| !["control", "aux", "centre"].contains(&i.0)) {
            return Err(refuse(f, "control stands alone: the control points of cubic pieces that follow each other, 4, 7, 10 ... points"));
        }
        if v.len() < 8 || v.len() % 6 != 2 {
            return Err(refuse(f, "control needs 4, 7, 10 ... points (the last point of a piece is the first of the next)"));
        }
        let q: Vec<P2> = v.chunks(2).map(pair).collect();
        let spans: Vec<Span> = (0..q.len() / 3).map(|i| Span::cubic([q[3 * i], q[3 * i + 1], q[3 * i + 2], q[3 * i + 3]])).collect();
        o.put("control", v.clone());
        let pos = format!("{}{}", text(q[0] == q[q.len() - 1], &spans), aux_flag(&p, &mut o)?);
        return Ok(o.finish("spline", pos));
    }
    let all: Vec<String> = p.items.iter().filter(|i| ["points", "point"].contains(&i.0)).flat_map(|i| i.1.iter().cloned()).collect();
    if all.is_empty() || all.len() % 2 == 1 {
        return Err(refuse(f, "the points are missing or do not come as pairs x y"));
    }
    only_one(f, &p, "start_angle", "start_along")?;
    only_one(f, &p, "end_angle", "end_along")?;
    o.put("points", all.clone());
    let closed = p.has("closed");
    let mut ends = String::new();
    for (angle, along) in [("start_angle", "start_along"), ("end_angle", "end_along")] {
        if let Some(v) = p.one(angle) {
            o.put(angle, vec![v.to_string()]);
            ends += &format!(" 1 {v}");
        } else if let Some(v) = p.one(along) {
            if v.parse::<usize>().is_err() {
                return Err(refuse(f, &format!("{along} needs the number of a line of this sketch")));
            }
            o.put(along, vec![String::from("line"), v.to_string()]);
            ends += &format!(" 2 {v}");
        } else {
            ends += " 0 0";
        }
    }
    if closed {
        if p.has("start_along") || p.has("end_along") || p.has("start_angle") || p.has("end_angle") {
            return Err(refuse(f, "a closed spline has no ends: no direction at them"));
        }
        o.put("closed", vec![]);
    }
    let even = spacing(f, p.one("spacing"))?;
    if let Some(w) = p.one("spacing") {
        o.put("spacing", vec![w.to_string()]);
    }
    let pos = format!("spline {} {}{ends} {}{}", closed as u8, (even == Spacing::Centripetal) as u8, all.join(" "), aux_flag(&p, &mut o)?);
    Ok(o.finish("spline", pos))
}

fn ellipse(args: &[String]) -> Result<Norm, String> {
    let f = &ELLIPSE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    match p.get("at") {
        Some(v) => o.put("at", v.clone()),
        None => o.fill("at", vec![String::from("0"), String::from("0")]),
    }
    let r = p.get("radii").ok_or_else(|| refuse(f, "radii is missing: its two radii, the first along the angle"))?;
    o.put("radii", r.clone());
    let angle = value(&given_or(&p, &mut o, "angle", "0"));
    let e = Ellipse { at: pair(&o.get("at")), radii: pair(r), angle };
    e.check().map_err(|t| format!("ellipse: {t}"))?;
    let (closed, spans) = match (p.one("from_angle"), p.one("to_angle")) {
        (None, None) => (true, e.whole()),
        (Some(a), Some(b)) => {
            o.put("from_angle", vec![a.to_string()]);
            o.put("to_angle", vec![b.to_string()]);
            // the rays from the centre in these directions
            let ray = |a: &str| {
                let (s, c) = crate::curves::turned(value(a));
                e.toward([e.at[0] + c, e.at[1] + s]).0
            };
            let sweep = value(b) - value(a);
            if sweep.abs() < num!(length.smallest_size.solids) || sweep.abs() >= 360.0 {
                return Err(refuse(f, "from_angle and to_angle are two directions from the centre, less than a turn apart (the whole ellipse: leave both out)"));
            }
            let (t0, mut t1) = (ray(a), ray(b));
            while t1 <= t0 + num!(param.range_end.boolean) {
                t1 += std::f64::consts::TAU;
            }
            (false, e.arc(t0, t1))
        }
        _ => return Err(refuse(f, "an arc needs both from_angle and to_angle (it runs counter-clockwise from the one to the other)")),
    };
    let pos = format!("{}{}", text(closed, &spans), aux_flag(&p, &mut o)?);
    Ok(o.finish("ellipse", pos))
}

fn parabola(args: &[String]) -> Result<Norm, String> {
    let f = &PARABOLA;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let said = |t: String| format!("parabola: {t}");
    let three: Vec<String> = p.items.iter().filter(|i| i.0 == "through").flat_map(|i| i.1.iter().cloned()).collect();
    let span = if p.has("through") {
        let v = &three;
        if p.items.iter().any(|i| !["through", "angle", "aux", "centre"].contains(&i.0)) {
            return Err(refuse(f, "a parabola is given by vertex and focus, or by through (three points) and angle (the direction its axis opens to): not both"));
        }
        if v.len() != 6 {
            return Err(refuse(f, "through needs three points"));
        }
        o.put("through", v.clone());
        let angle = value(&given_or(&p, &mut o, "angle", "90"));
        Parabola::through([pair(&v[0..]), pair(&v[2..]), pair(&v[4..])], angle).map_err(said)?
    } else {
        let (Some(v), Some(q)) = (p.get("vertex"), p.get("focus")) else { return Err(refuse(f, "vertex and focus are missing (or through with three points)")) };
        if p.has("angle") {
            return Err(refuse(f, "angle belongs to through: the axis runs from the vertex to the focus"));
        }
        o.put("vertex", v.clone());
        o.put("focus", q.clone());
        let k = Parabola { vertex: pair(v), focus: pair(q) };
        let (a, b) = match (p.one("height"), p.one("from"), p.one("to")) {
            (Some(h), None, None) => {
                if !(value(h) > 0.0) {
                    return Err(refuse(f, "height is how far it goes along its axis from the vertex: above 0"));
                }
                o.put("height", vec![h.to_string()]);
                let r = k.reach(value(h));
                match given_or(&p, &mut o, "half", "both").as_str() {
                    "both" => (-r, r),
                    "right" => (0.0, r),
                    "left" => (0.0, -r),
                    w => return Err(refuse(f, &format!("half is right, left (seen from the vertex to the focus) or both, not {w}"))),
                }
            }
            (None, Some(a), Some(b)) => {
                if p.has("half") {
                    return Err(refuse(f, "half belongs to height"));
                }
                o.put("from", vec![a.to_string()]);
                o.put("to", vec![b.to_string()]);
                (value(a), value(b))
            }
            _ => return Err(refuse(f, "say how far it goes: height (along the axis), or from and to (two distances from the axis, to its right above 0, to its left below)")),
        };
        k.arc(a, b).map_err(said)?
    };
    let pos = format!("{}{}", text(false, &[span]), aux_flag(&p, &mut o)?);
    Ok(o.finish("parabola", pos))
}

fn one_conic(args: &[String]) -> Result<Norm, String> {
    let f = &CONIC;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let mut at = |name: &'static str| -> Result<P2, String> {
        let v = p.get(name).ok_or_else(|| refuse(f, &format!("{name} is missing")))?;
        o.put(name, v.clone());
        Ok(pair(v))
    };
    let (a, b, c) = (at("from")?, at("to")?, at("apex")?);
    let rho = value(&given_or(&p, &mut o, "rho", "0.5"));
    let span = conic(a, b, c, rho).map_err(|t| format!("conic: {t}"))?;
    let pos = format!("{}{}", text(false, &[span]), aux_flag(&p, &mut o)?);
    Ok(o.finish("conic", pos))
}

// ---------------------------------------------------------------- poly with curves

enum Way {
    Line(P2),
    /// its end and its bulge
    Arc(P2, f64),
    Spans(Vec<Span>),
    /// a spline that waits for the directions of its neighbours: its points, the directions said, which ends are smooth
    Spline(Vec<P2>, [Option<f64>; 2], [bool; 2], Spacing),
}

impl Way {
    // the direction (degrees) at an end, `a`: where it starts
    fn angle(&self, a: P2, at_end: bool) -> Option<f64> {
        let d = match self {
            Way::Line(b) => [b[0] - a[0], b[1] - a[1]],
            Way::Arc(b, bulge) => Piece::bulged(a, *b, *bulge).way(at_end),
            Way::Spans(v) => if at_end { v[v.len() - 1].way(true) } else { v[0].way(false) },
            Way::Spline(_, ends, ..) => return ends[at_end as usize],
        };
        Some(d[1].atan2(d[0]).to_degrees())
    }
    fn end(&self) -> P2 {
        match self {
            Way::Line(b) | Way::Arc(b, _) => *b,
            Way::Spans(v) => v[v.len() - 1].end(),
            Way::Spline(p, ..) => p[p.len() - 1],
        }
    }
}

/// the values after place `i` as long as their names are among `names`; each once
fn after<'a>(p: &'a Pairs, i: &mut usize, names: &[&str]) -> Vec<(&'static str, &'a Vec<String>)> {
    let mut v: Vec<(&'static str, &Vec<String>)> = vec![];
    while let Some((n, w)) = p.items.get(*i) {
        if !names.contains(n) || v.iter().any(|x| x.0 == *n) {
            break;
        }
        v.push((n, w));
        *i += 1;
    }
    v
}

/// `poly` with at least one curve among its sides
pub(crate) fn poly(args: &[String]) -> Result<Norm, String> {
    let f = &POLY;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let mut start: Option<P2> = None;
    let mut ways: Vec<Way> = vec![];
    let mut i = 0;
    while i < p.items.len() {
        let (name, v) = (p.items[i].0, &p.items[i].1);
        i += 1;
        let here = ways.last().map(|w| w.end()).or(start);
        let begun = || here.ok_or_else(|| refuse(f, &format!("{name} goes on from a point: write points <x> <y> first")));
        match name {
            "points" | "point" => {
                if v.len() % 2 == 1 {
                    return Err(refuse(f, "the points do not come as pairs x y"));
                }
                for q in v.chunks(2).map(pair) {
                    if start.is_none() { start = Some(q) } else { ways.push(Way::Line(q)) }
                }
                match o.items.last_mut() {
                    Some(("points", all)) => all.extend(v.iter().cloned()),
                    _ => o.put("points", v.clone()),
                }
            }
            "arc" => {
                // the reader of an arc is that of poly without curves
                let a = begun()?;
                let more = after(&p, &mut i, &["around", "left", "right"]);
                let mut line = format!("points {} {} arc {} {}", num_text(a[0]), num_text(a[1]), v[0], v[1]);
                more.iter().for_each(|(n, w)| line += &format!(" {n} {}", w.join(" ")));
                let made = crate::pairs::points_of_poly(&crate::pairs::tokens(&line))?;
                let bulge = made.pos.split(' ').nth(3).map_or(0.0, value);
                ways.push(Way::Arc(pair(v), bulge));
                o.put("arc", v.clone());
                more.iter().filter(|m| m.0 == "around").for_each(|m| o.put("around", m.1.clone()));
                o.put(if bulge > 0.0 { "left" } else { "right" }, vec![]);
            }
            "spline" => {
                let a = begun()?;
                if v.len() % 2 == 1 {
                    return Err(refuse(f, "the points of the spline do not come as pairs x y"));
                }
                let mut q = vec![a];
                q.extend(v.chunks(2).map(pair));
                o.put("spline", v.clone());
                let (mut ends, mut smooth, mut even) = ([None; 2], [false; 2], Spacing::Chord);
                for (n, w) in after(&p, &mut i, &["start_angle", "end_angle", "smooth", "spacing"]) {
                    match n {
                        "start_angle" => ends[0] = Some(value(&w[0])),
                        "end_angle" => ends[1] = Some(value(&w[0])),
                        "spacing" => even = spacing(f, Some(&w[0]))?,
                        _ => {
                            smooth = match w[0].as_str() {
                                "start" => [true, false],
                                "end" => [false, true],
                                "both" => [true, true],
                                x => return Err(refuse(f, &format!("smooth is start, end or both (there the spline goes on from its neighbour without a corner), not {x}"))),
                            }
                        }
                    }
                    o.put(n, w.clone());
                }
                if (0..2).any(|k| smooth[k] && ends[k].is_some()) {
                    return Err(refuse(f, "an end of a spline is smooth or has an angle: not both"));
                }
                ways.push(Way::Spline(q, ends, smooth, even));
            }
            "parabola" | "conic" => {
                let (a, b) = (begun()?, pair(v));
                let more = after(&p, &mut i, &["apex", "rho"]);
                let got = |n: &str| more.iter().find(|m| m.0 == n).map(|m| m.1);
                let Some(c) = got("apex") else { return Err(refuse(f, &format!("after {name} <x> <y> (where it ends) comes apex <x> <y> (where the tangents of both ends meet)"))) };
                let rho = match (name, got("rho")) {
                    ("parabola", Some(_)) => return Err(refuse(f, "a parabola has rho 0.5: with another one it is a conic")),
                    ("parabola", None) => 0.5,
                    (_, Some(r)) => value(&r[0]),
                    _ => return Err(refuse(f, "conic needs rho: 0.5 a parabola, less an ellipse, more a hyperbola")),
                };
                ways.push(Way::Spans(vec![conic(a, b, pair(c), rho).map_err(|t| format!("poly: {t}"))?]));
                o.put(name, v.clone());
                more.iter().for_each(|m| o.put(m.0, m.1.clone()));
            }
            "ellipse" => {
                let (a, b) = (begun()?, pair(v));
                let more = after(&p, &mut i, &["around", "radii", "angle", "left", "right"]);
                let got = |n: &str| more.iter().find(|m| m.0 == n).map(|m| m.1);
                let (Some(c), Some(r)) = (got("around"), got("radii")) else { return Err(refuse(f, "after ellipse <x> <y> (where it ends) come around <x> <y> (its centre) and radii <a> <b>")) };
                let e = Ellipse { at: pair(c), radii: pair(r), angle: got("angle").map_or(0.0, |w| value(&w[0])) };
                let turn = match (got("left").is_some(), got("right").is_some()) {
                    (true, false) => Some(true),
                    (false, true) => Some(false),
                    (false, false) => None,
                    _ => return Err(refuse(f, "left and right together: give one of them")),
                };
                let (spans, left) = ellipse_side(&e, a, b, turn)?;
                ways.push(Way::Spans(spans));
                o.put(name, v.clone());
                more.iter().filter(|m| !["left", "right"].contains(&m.0)).for_each(|m| o.put(m.0, m.1.clone()));
                o.put(if left { "left" } else { "right" }, vec![]);
            }
            "aux" | "centre" => {}
            other => return Err(refuse(f, &format!("{other} belongs behind the side it describes"))),
        }
    }
    let start = start.ok_or_else(|| refuse(f, "the outline has no point to start from"))?;
    // the last side may end where the outline starts; else a line closes it
    let last = ways.last().map_or(start, |w| w.end());
    if (last[0] - start[0]).hypot(last[1] - start[1]) > num!(length.same_point.model) {
        ways.push(Way::Line(start));
    }
    if ways.len() < 2 && !matches!(ways.first(), Some(Way::Spline(..))) {
        return Err(refuse(f, "an outline needs more than one side"));
    }
    let n = ways.len();
    let begin = |k: usize| if k == 0 { start } else { ways[k - 1].end() };
    let mut pos = format!("curves 1 {} {}", num_text(start[0]), num_text(start[1]));
    for (k, w) in ways.iter().enumerate() {
        match w {
            Way::Line(b) => pos += &format!(" 1 {} {}", num_text(b[0]), num_text(b[1])),
            Way::Arc(b, bulge) => pos += &format!(" 2 {} {} {}", num_text(b[0]), num_text(b[1]), num_text(*bulge)),
            Way::Spans(v) => v.iter().for_each(|s| pos += &side_text(s)),
            Way::Spline(q, ends, smooth, even) => {
                let mut ends = *ends;
                for (e, j) in [(0, (k + n - 1) % n), (1, (k + 1) % n)] {
                    if smooth[e] {
                        // (the neighbour before is met at its end, the one behind at its start)
                        ends[e] = Some(ways[j].angle(begin(j), e == 0).filter(|_| j != k).ok_or("poly: smooth: the side beside is a spline without a direction there: give one of the two an angle (start_angle, end_angle)")?);
                    }
                }
                let spans = crate::curves::spline(q, false, ends, *even).map_err(|t| format!("poly: {t}"))?;
                spans.iter().for_each(|s| pos += &side_text(s));
            }
        }
    }
    pos += aux_flag(&p, &mut o)?;
    Ok(o.finish("poly", pos))
}

// the arc of an ellipse between two points that lie on it (but for the last digit written); `left`: counter-clockwise, None: the shorter way
fn ellipse_side(e: &Ellipse, a: P2, b: P2, left: Option<bool>) -> Result<(Vec<Span>, bool), String> {
    e.check().map_err(|t| format!("poly: {t}"))?;
    for q in [a, b] {
        let on = e.toward(q).1;
        let off = (on[0] - q[0]).hypot(on[1] - q[1]);
        if off > num!(length.same_geometry.model_arc_fit) {
            return Err(format!("poly: {} {} lies {} mm beside that ellipse; from its centre in that direction it has the point {:.6} {:.6} (write the numbers with six decimals or more)", num_text(q[0]), num_text(q[1]), num_text(off), on[0], on[1]));
        }
    }
    if (a[0] - b[0]).hypot(a[1] - b[1]) <= num!(length.same_geometry.model_arc_fit) {
        return Err(String::from("poly: an arc of an ellipse has two ends (a whole one: ellipse at <x> <y> radii <a> <b>)"));
    }
    // the radii that go through both points as they are written: 1 / a^2 and 1 / b^2 from two equations
    let (s, c) = crate::curves::turned(e.angle);
    let own = |q: P2| {
        let d = [q[0] - e.at[0], q[1] - e.at[1]];
        [(d[0] * c + d[1] * s).powi(2), (d[1] * c - d[0] * s).powi(2)]
    };
    let (p, q) = (own(a), own(b));
    let det = p[0] * q[1] - p[1] * q[0];
    let r = [(q[1] - p[1]) / det, (p[0] - q[0]) / det].map(|x: f64| 1.0 / x.sqrt());
    let near = (0..2).all(|k| (r[k] - e.radii[k]).abs() <= num!(length.same_geometry.model_ellipse_side) * e.radii[k]);
    let e = if near { Ellipse { radii: r, ..*e } } else { *e };
    let (t0, t1) = (e.toward(a).0, e.toward(b).0);
    let turn = (t1 - t0).rem_euclid(std::f64::consts::TAU);
    let left = match left {
        Some(l) => l,
        None if (turn - std::f64::consts::PI).abs() <= num!(angle.full_turn.boolean) => return Err(String::from("poly: this arc is half an ellipse: say on which side it goes: left (it turns left, counter-clockwise) or right")),
        None => turn < std::f64::consts::PI,
    };
    let mut v = match left {
        true => e.arc(t0, t0 + turn),
        false => e.arc(t1, t1 + std::f64::consts::TAU - turn).iter().rev().map(|s| s.reversed()).collect(),
    };
    let n = v.len();
    v[0].p[0] = a;
    v[n - 1].p[2] = b;
    Ok((v, left))
}
