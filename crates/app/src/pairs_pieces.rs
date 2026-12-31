// the commands that change pieces of the open sketch, read as name-value pairs (a child of pairs.rs): `aux helper <n> turn`, `movepiece`,
// `mirrorpiece`; the word `line`; and where a pull stands
use super::*;

/// `aux helper 2 turn 30 about 0 0`: a helper line that is there is turned (doc_helpers.rs)
pub(super) fn helper_set(p: &Pairs, n: &str) -> Result<Norm, String> {
    let (Some(by), Some(at)) = (p.one("turn"), p.get("about")) else { return Err(refuse(&AUX, "for a helper line that is there: aux helper <n> turn <degrees> about <x> <y>   (movepiece helper <n> by <x> <y> shifts it, delete helper <n> takes it away)")) };
    let mut o = Out::new();
    o.put("helper", vec![n.to_string()]);
    o.put("turn", vec![by.to_string()]);
    o.put("about", at.clone());
    Ok(o.finish("aux", format!("auxset {n} turn {by} about {}", at.join(" "))))
}

// the named lists of pieces, sorted, each number once
fn pieces(f: &Form, p: &Pairs, names: &[&'static str], o: &mut Out) -> Result<(), String> {
    for name in names {
        let word = match *name {
            "circle" => "circle",
            "helper" => "helper line",
            _ => "line",
        };
        let mut n = p.get(name).cloned().unwrap_or_default().iter().map(|w| w.parse::<usize>().map_err(|_| refuse(f, &format!("{w} is no number of a {word}")))).collect::<Result<Vec<_>, _>>()?;
        n.sort_unstable();
        n.dedup();
        if !n.is_empty() {
            o.put(name, n.iter().map(|n| n.to_string()).collect());
        }
    }
    Ok(())
}

fn said(o: &Out) -> String {
    o.items.iter().map(|(n, v)| format!("{n} {}", v.join(" "))).collect::<Vec<_>>().join(" ")
}

const MOVEPIECE: Form = Form { cmd: "movepiece", example: "movepiece line 1 2 circle 0 by 5 -3   or   movepiece line 1 from 0 0 to 12 7.5   (that point goes there)   or   movepiece end 3 by 0 10   or   movepiece helper 0 by 0 5", names: &[("line", REST), ("circle", REST), ("start", REST), ("end", REST), ("helper", REST), ("by", 2), ("from", 2), ("to", 2)], repeat: NO, text: NO };

/// pieces of the open sketch go by a way, or from a point to a point: lines, circles, single ends of lines, helper lines (doc_move.rs)
pub(super) fn move_piece(args: &[String]) -> Result<Norm, String> {
    let f = &MOVEPIECE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    pieces(f, &p, &["line", "circle", "start", "end", "helper"], &mut o)?;
    if o.items.is_empty() {
        return Err(refuse(f, "say what moves: line, circle, start, end or helper with numbers"));
    }
    let what = said(&o);
    let by = match (p.get("by"), p.get("from"), p.get("to")) {
        (Some(by), None, None) => {
            o.put("by", by.clone());
            by.clone()
        }
        (None, Some(a), Some(b)) => {
            o.put("from", a.clone());
            o.put("to", b.clone());
            (0..2).map(|k| num_text(crate::drawing::clean(value(&b[k]) - value(&a[k])))).collect()
        }
        (None, None, None) => return Err(refuse(f, "the way is missing: by <x> <y>, or from <x> <y> to <x> <y>")),
        (None, ..) => return Err(refuse(f, "from and to go together: from <x> <y> to <x> <y>")),
        _ => return Err(refuse(f, "either by, or from and to")),
    };
    Ok(o.finish("movepiece", format!("movepiece {what} by {}", by.join(" "))))
}

const MIRRORPIECE: Form = Form { cmd: "mirrorpiece", example: "mirrorpiece line 1 2 circle 0 about line 4   or   mirrorpiece line 1 helper 2 about helper 1", names: &[("line", REST), ("circle", REST), ("helper", REST), ("about", 2)], repeat: &["about"], text: &["about"] };

/// mirror images of pieces of the open sketch (doc_mirror.rs)
pub(super) fn mirror_piece(args: &[String]) -> Result<Norm, String> {
    let f = &MIRRORPIECE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    pieces(f, &p, &["line", "circle", "helper"], &mut o)?;
    if o.items.is_empty() {
        return Err(refuse(f, "say what is mirrored: line, circle or helper with numbers"));
    }
    // (`about` once for each mirror line; a line that is named twice counts once)
    let mut about: Vec<&Vec<String>> = vec![];
    for (_, one) in p.items.iter().filter(|i| i.0 == "about") {
        if !matches!(one[0].as_str(), "line" | "helper") || one[1].parse::<usize>().is_err() {
            return Err(refuse(f, "about names one line: about line <n>, or about helper <n>"));
        }
        if !about.contains(&one) {
            about.push(one);
        }
    }
    if about.is_empty() {
        return Err(refuse(f, "about is missing: about line <n>, or about helper <n>"));
    }
    about.into_iter().for_each(|a| o.put("about", a.clone()));
    let pos = format!("mirrorpiece {}", said(&o));
    Ok(o.finish("mirrorpiece", pos))
}

const ROUNDCORNER: Form = Form { cmd: "roundcorner", example: "roundcorner line 0 1 radius 2   (the two straight lines that meet in the corner)", names: &[("line", 2), ("radius", 1)], repeat: NO, text: NO };

/// the corner of two lines of the open sketch is rounded (doc_corner.rs)
pub(super) fn round_corner(args: &[String]) -> Result<Norm, String> {
    let f = &ROUNDCORNER;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let lines = p.get("line").ok_or_else(|| refuse(f, "say the two lines: line <a> <b>"))?;
    if lines.iter().any(|w| w.parse::<usize>().is_err()) {
        return Err(refuse(f, "line takes the numbers of the two lines"));
    }
    o.put("line", lines.clone());
    let radius = p.one("radius").ok_or_else(|| refuse(f, "radius <mm> is missing"))?;
    o.put("radius", vec![radius.to_string()]);
    let pos = format!("roundcorner {}", said(&o));
    Ok(o.finish("roundcorner", pos))
}

const LINE: Form = Form { cmd: "line", example: "line from 0 0 to 10 0   or   line from 0 0 to 10 0 aux   or, at an angle: line from 0 0 angle 30 length 40   line from 0 0 angle 30 onto line 3   or, touching: line touching circle 2 angle 30 length 40 near 50 20   line from 0 0 touching circle 2 near 20 5   line touching circle 2 circle 5 near 10 20 60 25   (an arc is numbered with the lines: touching line 4)", names: &[("from", 2), ("to", 2), ("aux", 0), ("center", 0), ("angle", 1), ("length", 1), ("onto", 2), ("parallel", 2), ("touching", REST), ("near", REST)], repeat: NO, text: &["onto", "parallel", "touching"] };

/// one straight line (a chain of two points); `aux`: an auxiliary line. With an angle or something it touches: doc_touching.rs
pub(super) fn line(args: &[String]) -> Result<Norm, String> {
    let f = &LINE;
    let p = parse(f, args)?;
    let mut o = Out::new();
    if ["angle", "length", "onto", "parallel", "touching", "near"].iter().any(|n| p.has(n)) {
        for name in ["from", "touching", "angle", "parallel", "length", "to", "onto", "near"] {
            if let Some(v) = p.get(name) {
                o.put(name, v.clone());
            }
        }
        let words = said(&o);
        crate::doc::Wish::read(&words.split(' ').collect::<Vec<_>>()).map_err(|e| refuse(f, &e))?;
        let pos = format!("touchline {words}{}", aux_flag(&p, &mut o)?);
        return Ok(o.finish("line", pos));
    }
    let a = p.get("from").ok_or_else(|| refuse(f, "from <x> <y> is missing"))?;
    let b = p.get("to").ok_or_else(|| refuse(f, "to <x> <y> is missing"))?;
    o.put("from", a.clone());
    o.put("to", b.clone());
    let pos = format!("chain {} {} {} {}{}", a[0], a[1], b[0], b[1], aux_flag(&p, &mut o)?);
    Ok(o.finish("line", pos))
}

/// `shift`, `back`, `symmetric` and `each_side` of a pull (stand.rs), for the inner line. What says nothing (0) is left out
pub(super) fn stand_words(f: &Form, p: &Pairs, o: &mut Out) -> Result<String, String> {
    let mut stand = crate::doc::Stand::default();
    for name in ["shift", "back"] {
        if let Some(v) = p.one(name).filter(|v| value(v) != 0.0) {
            *(if name == "shift" { &mut stand.shift } else { &mut stand.back }) = value(v);
            o.put(name, vec![v.to_string()]);
        }
    }
    for (name, on) in [("symmetric", &mut stand.even), ("each_side", &mut stand.each)] {
        if p.has(name) {
            *on = true;
            o.put(name, vec![]);
        }
    }
    let h = o.items.iter().find(|i| i.0 == "height").and_then(|i| i.1.first()).map_or(0.0, |h| value(h));
    stand.check(h).map_err(|e| refuse(f, &e))?;
    Ok(stand.words())
}
