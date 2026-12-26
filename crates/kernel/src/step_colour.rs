// STEP reader: colours as plain data (ISO 10303-46 presentation: styled_item ->
// presentation_style_assignment -> surface_style_usage -> surface_side_style ->
// surface_style_fill_area -> fill_area_style -> fill_area_style_colour -> colour_rgb).
// A chain that is not clear gives no colour; colours never refuse a file.

use crate::p21::Val;
use crate::step_read::{as_f64, as_ref, Rd};
use std::collections::HashMap;

// entities a colour is looked for through (no shape entity, no curve style)
const STYLE_PATH: &[&str] = &[
    "PRESENTATION_STYLE_ASSIGNMENT",
    "SURFACE_STYLE_USAGE",
    "SURFACE_SIDE_STYLE",
    "SURFACE_STYLE_FILL_AREA",
    "FILL_AREA_STYLE",
    "FILL_AREA_STYLE_COLOUR",
];

fn predefined(name: &str) -> Option<[f64; 3]> {
    Some(match name {
        "black" => [0.0, 0.0, 0.0],
        "red" => [1.0, 0.0, 0.0],
        "green" => [0.0, 1.0, 0.0],
        "blue" => [0.0, 0.0, 1.0],
        "yellow" => [1.0, 1.0, 0.0],
        "magenta" => [1.0, 0.0, 1.0],
        "cyan" => [0.0, 1.0, 1.0],
        "white" => [1.0, 1.0, 1.0],
        _ => return None,
    })
}

// the one colour found below `id` along the style path; None if none or several differ
fn colour_below(rd: &Rd, id: u64, depth: usize, out: &mut Vec<[f64; 3]>) {
    if depth > int!(limit.most.step_colour_below_2) || out.len() > int!(limit.most.step_colour_below) {
        return;
    }
    let Some(e) = rd.p.ents.get(&id) else { return };
    if e.is_complex() {
        return;
    }
    let ps = &e.parts[0].1;
    match e.name() {
        "COLOUR_RGB" => {
            let c = [ps.get(1).and_then(as_f64), ps.get(2).and_then(as_f64), ps.get(3).and_then(as_f64)];
            if let [Some(r), Some(g), Some(b)] = c {
                if [r, g, b].iter().all(|x| (0.0..=1.0).contains(x)) {
                    out.push([r, g, b]);
                }
            }
        }
        "DRAUGHTING_PRE_DEFINED_COLOUR" => {
            if let Some(Val::Str(n)) = ps.first() {
                if let Some(c) = predefined(n) {
                    out.push(c);
                }
            }
        }
        n if STYLE_PATH.contains(&n) => {
            fn refs(v: &Val, o: &mut Vec<u64>) {
                match v {
                    Val::Ref(r) => o.push(*r),
                    Val::List(l) => l.iter().for_each(|x| refs(x, o)),
                    _ => {}
                }
            }
            let mut next = Vec::new();
            ps.iter().for_each(|v| refs(v, &mut next));
            for r in next {
                colour_below(rd, r, depth + 1, out);
            }
        }
        _ => {}
    }
}

/// item -> colour, from STYLED_ITEM and OVER_RIDING_STYLED_ITEM in file order (a later one
/// wins). Styles of one use in an assembly (CONTEXT_DEPENDENT_OVER_RIDING_STYLED_ITEM) are
/// not read.
pub(crate) fn colours(rd: &Rd) -> HashMap<u64, [f64; 3]> {
    let mut out = HashMap::new();
    for &id in &rd.p.order {
        let e = &rd.p.ents[&id];
        if e.is_complex() || !matches!(e.name(), "STYLED_ITEM" | "OVER_RIDING_STYLED_ITEM") {
            continue;
        }
        let ps = &e.parts[0].1;
        let (Some(Val::List(styles)), Some(item)) = (ps.get(1), ps.get(2).and_then(as_ref)) else { continue };
        let mut found = Vec::new();
        for s in styles {
            if let Some(r) = as_ref(s) {
                colour_below(rd, r, 0, &mut found);
            }
        }
        let Some(&first) = found.first() else { continue };
        if found.iter().all(|c| *c == first) {
            out.insert(item, first);
        }
    }
    out
}
