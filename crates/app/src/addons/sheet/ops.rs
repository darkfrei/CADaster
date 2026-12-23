// the text commands of the sheet add-on: `sheet.<operation>`, in name value pairs
// (see pairs.rs). A bare `sheet` does nothing: there are many ways to make a sheet, each has
// its own operation. The commands the core reads (`sheet`, `tray`, `box`, `flat`, `clashes`
// inside doc.rs and project.rs) are not words of the user any more: this file turns the
// operations into them.
//
//   sheet.plate    a flat sheet from a closed outline
//   sheet.profile  a bent sheet from an open chain of lines
//   sheet.tray     a box folded from one sheet (floor and four walls)
//   sheet.box      a sheet-metal box from a block
//   sheet.flat     the flat blank of a bent sheet, a tray or a flanged plate
//   sheet.clashes  pairs of parts of a flanged plate that are near each other
//   sheet.flange   bends sides of a plate: handed on to the flange code unchanged (same word)
use crate::pairs::*;

pub(crate) const OPERATIONS: &str = "\
sheet.plate     a flat sheet from a closed outline:  sheet.plate thickness 4 radius 10 k 0.33
sheet.profile   a bent sheet from an open chain of lines:  sheet.profile thickness 4 radius 10 k 0.33 length 50 flip
sheet.tray      a box folded from one sheet:  sheet.tray width 200 depth 120 bend 90 50
sheet.box       a sheet-metal box from a block:  sheet.box part \"Part.1\" base bottom open top
sheet.flat      the flat blank:  sheet.flat row \"Part.1\" gap 0.2
sheet.clashes   pairs of parts that are nearer than a distance:  sheet.clashes distance 0.5
sheet.flange    bend sides of a plate up:  sheet.flange side 0 angle 90 height 30
sheet.unfold_view   the picture flat or folded, the model stays:  sheet.unfold_view on row \"Part.1\"
sheet.bend_anim     plays the unfolding and folding again:  sheet.bend_anim row \"Part.1\"
Every name is optional: thickness, radius and k are those of the Sheet button when left out.";

/// the words of sheet.flange (its refusal text and the help box name them from here)
pub(crate) const FLANGE_WORDS: &str = "side, sides, angle, height, length, ends, rim, inset, slit, gap, priority, level [shortest|longest] or off";

/// the old words of the core that are operations of this add-on now
pub(crate) const OLD_WORDS: &[(&str, &str)] = &[("tray", "sheet.tray"), ("box", "sheet.box"), ("flat", "sheet.flat"), ("clashes", "sheet.clashes")];

/// an old word of the core that is an operation of this add-on now
pub(crate) fn moved(word: &str) -> Option<&'static str> {
    OLD_WORDS.iter().find(|w| w.0 == word).map(|w| w.1)
}

/// thickness, radius and k of a sheet command that lacks them: from the settings and the sheet table
pub(crate) fn window_defaults(app: &crate::app::App, cmd: &str) -> Option<(String, Vec<String>)> {
    let word = cmd.split_whitespace().next()?;
    if !matches!(word, "sheet.plate" | "sheet.profile" | "sheet.tray" | "sheet.box") || ["thickness", "radius", "k"].iter().all(|n| has_word(cmd, n)) {
        return None;
    }
    let given = |n: &str| word_value(cmd, n).and_then(|v| v.replace(',', ".").parse::<f64>().ok());
    let t = given("thickness").unwrap_or(app.set.n("sheet.default_thickness_mm"));
    let s = app.sheet_of(t, false);
    let k = match given("radius") {
        Some(r) if !has_word(cmd, "k") => crate::library::k_of(r, t),
        _ => s.k,
    };
    Some(with_defaults(cmd, &[("thickness", format!("{t}")), ("radius", format!("{}", s.r)), ("k", format!("{k}"))]))
}

const PLATE: Form = Form { cmd: "sheet.plate", example: "sheet.plate thickness 4 radius 10 k 0.33   (thickness, radius and k of the Sheet button when left out; radius and k of the sheet table for the thickness given)", names: &[("thickness", 1), ("radius", 1), ("k", 1), ("flip", 0), ("regions", crate::pairs::REST), ("region", crate::pairs::REST), ("outline", crate::pairs::REST), ("hole", crate::pairs::REST), ("run", crate::pairs::REST), ("inner", 1)], repeat: crate::pairs::TAKEN_OFTEN, text: crate::pairs::TAKEN };
const PROFILE: Form = Form { cmd: "sheet.profile", example: "sheet.profile thickness 4 radius 10 k 0.33 length 50 flip   (the material lies on the left of the drawn lines, flip: right)", names: &[("thickness", 1), ("radius", 1), ("k", 1), ("length", 1), ("flip", 0), ("tray", 2)], repeat: NO, text: NO };
const TRAY: Form = Form { cmd: "sheet.tray", example: "sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 90 50   (a rim: bend 90 50 bend 90 15; bend 90 50 when left out)", names: &[("width", 1), ("depth", 1), ("thickness", 1), ("radius", 1), ("k", 1), ("bend", 2)], repeat: &["bend"], text: NO };
const FLAT: Form = Form { cmd: "sheet.flat", example: "sheet.flat row \"Part.1\" gap 0.2   (the selected row when row is left out; gap only for a tray)", names: &[("row", 1), ("gap", 1)], repeat: NO, text: &["row"] };
const CLASHES: Form = Form { cmd: "sheet.clashes", example: "sheet.clashes distance 0.5   (0.5 when left out)", names: &[("distance", 1)], repeat: NO, text: NO };
const BOX: Form = Form {
    cmd: "sheet.box",
    example: "sheet.box part \"Part.1\" base bottom open top open side 2 thickness 4 radius 10 k 0.33 lid side 1 gap 0.2   (faces as the block was made: bottom = the cap on the sketch plane, top, side N = the wall over side N of the outline; lid side N|split|none|auto; the selected row, the sheet of the Sheet button, gap 0.2 and the lid of the program when left out; propose only asks what the program would build)",
    names: &[("part", 1), ("base", REST), ("open", REST), ("thickness", 1), ("radius", 1), ("k", 1), ("lid", REST), ("gap", 1), ("propose", 0)],
    repeat: &["open"],
    text: &["part", "base", "open", "lid"],
};

/// thickness, radius and k together or none of them: the window fills in what is missing
fn sheet_numbers(f: &Form, p: &Pairs, o: &mut Out) -> Result<Option<[String; 3]>, String> {
    let v: Vec<Option<&str>> = ["thickness", "radius", "k"].iter().map(|n| p.one(n)).collect();
    if v.iter().all(|x| x.is_none()) {
        return Ok(None);
    }
    if v.iter().any(|x| x.is_none()) {
        return Err(refuse(f, "thickness, radius and k are not all given (the window fills them in from the sheet table; written out they come together)"));
    }
    let mut out = [String::new(), String::new(), String::new()];
    for (i, n) in ["thickness", "radius", "k"].into_iter().enumerate() {
        out[i] = v[i].unwrap_or("0").to_string();
        o.put(n, vec![out[i].clone()]);
    }
    Ok(Some(out))
}

fn plate_or_profile(op: &str, args: &[String]) -> Result<Norm, String> {
    let f = if op == "sheet.plate" { &PLATE } else { &PROFILE };
    let p = parse(f, args)?;
    let mut o = Out::new();
    let Some(n) = sheet_numbers(f, &p, &mut o)? else {
        return Err(refuse(f, "thickness, radius and k are missing (the window takes them from the settings and the sheet table; here nothing knows them)"));
    };
    let mut pos = format!("sheet {} {} {}", n[0], n[1], n[2]);
    if op == "sheet.profile" {
        if let Some(l) = p.one("length") {
            o.put("length", vec![l.to_string()]);
            pos += &format!(" length {l}");
        }
        if let Some(t) = p.get("tray") {
            o.put("tray", t.clone());
            pos += &format!(" tray {} {}", t[0], t[1]);
        }
        if p.has("flip") {
            o.put("flip", vec![]);
            pos += " flip";
        }
        pos += " profile";
    } else {
        if p.has("flip") {
            o.put("flip", vec![]);
            pos += " flip";
        }
        crate::pairs::take_words(f, &p, &mut o, &mut pos)?;
        pos += " plate";
    }
    Ok(o.finish(op, pos))
}

fn tray(args: &[String]) -> Result<Norm, String> {
    let f = &TRAY;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let mut pos = String::from("tray");
    for n in ["width", "depth"] {
        pos += &format!(" {}", need(f, &p, n, &mut o)?);
    }
    let Some(n) = sheet_numbers(f, &p, &mut o)? else {
        return Err(refuse(f, "thickness, radius and k are missing"));
    };
    pos += &format!(" {} {} {}", n[0], n[1], n[2]);
    let bends: Vec<Vec<String>> = p.items.iter().filter(|i| i.0 == "bend").map(|i| i.1.clone()).collect();
    if bends.is_empty() {
        o.fill("bend", vec![String::from("90"), String::from("50")]);
        pos += " 90 50";
    }
    for b in bends {
        pos += &format!(" {} {}", b[0], b[1]);
        o.put("bend", b);
    }
    Ok(o.finish("sheet.tray", pos))
}

/// the selected row, when exactly one is selected (the active part is not a default here)
fn selected_one(f: &Form, c: &Ctx, o: &mut Out, name: &'static str) -> Result<String, String> {
    match c.selected.as_slice() {
        [one] => {
            o.fill_as(name, vec![one.clone()], format!("the selected row {one}"));
            Ok(one.clone())
        }
        [] => Err(format!("{}: nothing is selected: select a row or name one with {name} <name>. Example: {}", f.cmd, f.example)),
        many => Err(format!("{}: {} rows are selected and this works on one: name one with {name} <name>. Example: {}", f.cmd, many.len(), f.example)),
    }
}

fn flat(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &FLAT;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let row = match p.one("row") {
        Some(r) => {
            o.put("row", vec![r.to_string()]);
            r.to_string()
        }
        None => selected_one(f, c, &mut o, "row")?,
    };
    let mut pos = format!("flat {row}");
    if let Some(g) = p.one("gap") {
        o.put("gap", vec![g.to_string()]);
        pos += &format!(" gap {g}");
    }
    Ok(o.finish("sheet.flat", pos))
}

fn clashes(args: &[String]) -> Result<Norm, String> {
    let p = parse(&CLASHES, args)?;
    let mut o = Out::new();
    let d = given_or(&p, &mut o, "distance", "0.5");
    Ok(o.finish("sheet.clashes", format!("clashes {d}")))
}

fn sheet_box(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &BOX;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let part = match p.one("part") {
        Some(v) => {
            o.put("part", vec![v.to_string()]);
            v.to_string()
        }
        None => selected_one(f, c, &mut o, "part")?,
    };
    // faces as the block was made: bottom, top, side N (one word each in the text of the core)
    use crate::addons::sheet::boxwrap::{faces_of, Face};
    let faces = |name: &str| -> Result<Vec<Face>, String> { faces_of(p.get(name).map(|v| v.as_slice()).unwrap_or(&[])).map_err(|e| refuse(f, &format!("{name}: {e}"))) };
    let base = faces("base")?;
    let [base] = base.as_slice() else { return Err(refuse(f, if base.is_empty() { "base is missing" } else { "base is one face" })) };
    o.put("base", base.word().split(' ').map(String::from).collect());
    let mut pos = format!("box {part} base {}", base.token());
    let open: Vec<Vec<String>> = p.items.iter().filter(|i| i.0 == "open").map(|i| i.1.clone()).collect();
    if !open.is_empty() {
        let mut all = vec![];
        for v in &open {
            all.extend(faces_of(v).map_err(|e| refuse(f, &format!("open: {e}")))?);
        }
        o.put("open", all.iter().flat_map(|x| x.word().split(' ').map(String::from).collect::<Vec<_>>()).collect());
        pos += &format!(" open {}", all.iter().map(|x| x.token()).collect::<Vec<_>>().join(" "));
    }
    if let Some(n) = sheet_numbers(f, &p, &mut o)? {
        pos += &format!(" sheet {} {} {}", n[0], n[1], n[2]);
    }
    if let Some(v) = p.get("lid") {
        let word = match v.as_slice() {
            [one] if matches!(one.as_str(), "split" | "none" | "auto") => one.clone(),
            _ => match faces_of(v).map_err(|e| refuse(f, &format!("lid: {e}")))?.as_slice() {
                [face] => face.token(),
                _ => return Err(refuse(f, "lid is one face (side N), split, none or auto")),
            },
        };
        o.put("lid", v.clone());
        pos += &format!(" lid {word}");
    }
    if let Some(v) = p.one("gap") {
        o.put("gap", vec![v.to_string()]);
        pos += &format!(" gap {v}");
    }
    if p.has("propose") {
        o.put("propose", vec![]);
        pos += " ?";
    }
    Ok(o.finish("sheet.box", pos))
}

/// `sheet.<operation>`: the text the core reads. `sheet.flange` goes on unchanged to the
/// flange code (the arm "flange" of doc.rs): its words are read there.
pub(crate) fn normalize(word: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    if let Some(new) = moved(word) {
        return Err(format!("{word}: this operation is a command of the sheet add-on now: {new}. {}", teach(new)));
    }
    if matches!(word, "sheet.plate" | "sheet.profile" | "sheet.tray" | "sheet.flat" | "sheet.clashes" | "sheet.box") && args.first().is_some_and(|a| is_number(a)) {
        return Err(format!("{word}: write name value pairs, not bare numbers. {}", teach(word)));
    }
    match word {
        "sheet.plate" | "sheet.profile" => plate_or_profile(word, args),
        "sheet.tray" => tray(args),
        "sheet.box" => sheet_box(args, c),
        "sheet.flat" => flat(args, c),
        "sheet.clashes" => clashes(args),
        "sheet.flange" => {
            // the flange code reads its own pairs (the arm "sheet.flange" of doc.rs)
            let line = format!("sheet.flange {}", args.join(" ")).trim().to_string();
            Ok(Norm { canon: line.clone(), pos: line, defaults: vec![] })
        }
        "sheet" => Err(format!("sheet alone does nothing: there are many ways to make a sheet, each has its own operation.\n{OPERATIONS}")),
        other => Err(format!("{other} is not an operation of the sheet add-on. The operations:\n{OPERATIONS}")),
    }
}

fn teach(word: &str) -> String {
    let line = OPERATIONS.lines().find(|l| l.starts_with(word)).unwrap_or("");
    format!("Example: {}", line.split_once(":  ").map(|x| x.1).unwrap_or(line))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx { height: 40.0, part: Some(String::from("\"Part.1\"")), selected: vec![String::from("\"Part.1\"")], inside: false, fillet_tolerance: None }
    }
    fn pos(cmd: &str) -> String {
        crate::pairs::normalize(cmd, &ctx()).unwrap().map(|n| n.pos).unwrap_or_else(|| String::from("-"))
    }
    fn err(cmd: &str) -> String {
        crate::pairs::normalize(cmd, &ctx()).err().unwrap_or_else(|| String::from("NO ERROR"))
    }

    #[test]
    fn operations_read_to_the_text_of_the_core() {
        assert_eq!(pos("sheet.plate thickness 2 radius 2 k 0.33"), "sheet 2 2 0.33 plate");
        assert_eq!(pos("sheet.profile k 0.33 thickness 2 radius 2 flip length 50"), "sheet 2 2 0.33 length 50 flip profile");
        assert_eq!(pos("sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 90 50 bend 90 15"), "tray 200 120 4 10 0.4 90 50 90 15");
        assert_eq!(pos("sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4"), "tray 200 120 4 10 0.4 90 50");
        assert_eq!(pos("sheet.flat"), "flat \"Part.1\"");
        assert_eq!(pos("sheet.flat row \"Part.1\" gap 0.2"), "flat \"Part.1\" gap 0.2");
        assert_eq!(pos("sheet.clashes"), "clashes 0.5");
        assert_eq!(pos("sheet.clashes distance=1"), "clashes 1");
        assert_eq!(pos("sheet.box part \"Part.1\" base bottom open top thickness 4 radius 10 k 0.33 lid split"), "box \"Part.1\" base bottom open top sheet 4 10 0.33 lid split");
        assert_eq!(pos("sheet.box k 0.33 base side 1 radius 10 thickness 4 part \"P\" propose"), "box \"P\" base side:1 sheet 4 10 0.33 ?");
        assert_eq!(pos("sheet.box base bottom open top side 2 open side 3 lid side 0"), "box \"Part.1\" base bottom open top side:2 side:3 lid side:0");
        assert!(err("sheet.box base -z open +z").contains("bottom (the cap on the sketch plane)"));
        assert!(err("sheet.box base bottom open +y").contains("world axes"));
        assert_eq!(pos("sheet.flange sides 0,3 angle 70 height 250"), "sheet.flange sides 0,3 angle 70 height 250");
    }

    #[test]
    fn a_bare_sheet_and_unknown_operations_teach() {
        for c in ["sheet", "sheet thickness 4", "sheet.xyz", "sheet.xyz thickness 4"] {
            let m = err(c);
            assert!(m.contains("sheet.plate") && m.contains("sheet.profile") && m.contains("sheet.box") && m.contains("sheet.flat"), "{c}: {m}");
        }
        assert!(err("sheet 4 10 0.33").contains("sheet.plate"));
    }

    #[test]
    fn old_words_say_their_new_name() {
        assert!(err("tray 200 120 4 10 0.4 90 50").contains("sheet.tray"));
        assert!(err("box \"Part.1\" base -z").contains("sheet.box"));
        assert!(err("flat Part.1").contains("sheet.flat"));
        assert!(err("clashes 0.5").contains("sheet.clashes"));
    }

    #[test]
    fn refusals_say_the_names() {
        let m = err("sheet.plate thickness 4 radius 10");
        assert!(m.contains("not all given") && m.contains("Names of sheet.plate: thickness, radius, k"), "{m}");
        assert!(err("sheet.plate").contains("thickness, radius and k are missing"));
        assert!(err("sheet.box base bottom thickness 4").contains("not all given"));
        assert!(err("sheet.profile thickness 4 thickness 5 radius 1 k 0.3").contains("given twice"));
    }
}
