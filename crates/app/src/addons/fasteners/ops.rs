// the text commands of the fasteners library. The parts (fasteners.bolt ...) are read by the
// shared module (addons/library.rs); here are the three that work on a part that is there:
// the thread tag, the mark "standard part" and the angle of the printed thread. And the old
// words: up to 0.0.47 all of these were words of the core (`bolt size M8`); they are refused and
// the answer shows the new form, as with the old bare numbers (0.0.35).
use crate::pairs::*;

pub(crate) const OPERATIONS: &str = "\
fasteners.bolt         a hexagon bolt:  fasteners.bolt size M8 length 30
fasteners.nut          a hexagon nut:  fasteners.nut size M8
fasteners.washer       a washer, plain or thick:  fasteners.washer size M8 thick
fasteners.countersunk  a countersunk screw with a hexagon socket:  fasteners.countersunk size M6 length 20
fasteners.capscrew     a socket head cap screw:  fasteners.capscrew size M6 length 16
fasteners.stud         a weld stud:  fasteners.stud size M12 length 30
fasteners.thread       a thread tag on a cylinder or a hole:  fasteners.thread circle 0 diameter 20 pitch 2.5
fasteners.threadform   the angle of the printed thread:  fasteners.threadform angle 90 row \"Bolt M8x30.1\"
fasteners.standard     marks a part as a standard part:  fasteners.standard name Washer row \"Part.1\"
Size and length are those of the settings when left out; the sizes: table fasteners, table threads.";

pub(crate) const HELP: &str = "\
# standard
fasteners.bolt [size M8] [length 30] [name <text>]   a hexagon bolt from addons/fasteners/fasteners-metric.lua (size and length of the settings when left out). Its origin lies under the head, the shank runs along +Z. Place it with: place row \"Bolt M8x30.1\" dz 5
fasteners.nut [size M8] [name <text>]            a hexagon nut; its origin lies in the middle of its lower face
fasteners.washer [size M8] [thick] [name <text>]   a plain washer, lying on z = 0; thick: a thick washer (DIN 7349)
A bolt carries a hidden NEGATIVE BODY: a cylinder as wide as the clearance hole and as long as the shank. Wherever the bolt stands, that hole is cut out of every other part it reaches (not out of standard parts); move the bolt and the hole moves. list shows \"cut by negative bodies\" or why a hole could not be cut. The bolt may stand in any direction, but each time its hole goes into or out of the material it must lie inside one flat face, clear of edges, round faces and other holes; a hole that cannot be cut is left out.
fasteners.countersunk [size M6] [length 20] [name <text>]   a countersunk screw with a hexagon socket: the top of its head is z = 0; it cuts its hole and its countersink
fasteners.capscrew [size M6] [length 16] [name <text>]   a socket head cap screw: origin under the head; its negative body has a counterbore, cut where the head is sunk into material
fasteners.stud [size M12] [length 30] [pt] [name <text>]   a weld stud: its weld face is z = 0, it stands along +Z; no hole; pt: the tip ignition type (M3 to M8)
[strength 8.8] [material steel] [coating zinc] on each of them: which execution; the first one of the norm that fits gives what is left out. The lists: addons/fasteners/iso-4017.lua (one file per norm; rows are switched off in the settings). The same size in another execution is another part on the same model (parts, part set, replace)
fasteners.threadform [angle <deg>] [row <row>]   the threaded standard part is printed (STL) with this angle between the flanks: 60 metric (the default), 90 prints without supports
fasteners.standard name <text> [row <row>] | fasteners.standard off   marks the part (the selected rows when row is left out) as a standard part (it is then not cut by negative bodies and not changed by commands until the mark is off)

Standard parts are PROTECTED: what would change their body is refused (sketch add|cut on a face, pulls, edit, cut|fuse|common with it as the row, mirror, hole, thread). They are placed, hidden, coloured, copied, exported and used as a tool like any part. To change one: copy row \"Bolt M8x30.1\" gives a part of your own; instance gives the same standard part once more. Parts of a library with kind = stock (profiles) are cut like any part.

# thread
fasteners.thread [circle <n>] diameter <mm> pitch <mm> [length <mm>]   a thread TAG on the cylinder or hole made by a circle of the open sketch (circle 0 when left out; diameter 20 pitch 2.5 is M20). The body stays smooth; the tag is a note that is shown and listed.
fasteners.thread [circle <n>] off             removes the tag
";

/// the old words of the core and what they are now
pub(crate) const OLD_WORDS: &[(&str, &str)] = &[
    ("bolt", "fasteners.bolt"),
    ("nut", "fasteners.nut"),
    ("washer", "fasteners.washer"),
    ("countersunk", "fasteners.countersunk"),
    ("capscrew", "fasteners.capscrew"),
    ("stud", "fasteners.stud"),
    ("thread", "fasteners.thread"),
    ("threadform", "fasteners.threadform"),
    ("standard", "fasteners.standard"),
];

const THREAD: Form = Form { cmd: "fasteners.thread", example: "fasteners.thread circle 0 diameter 20 pitch 2.5 length 15   or   fasteners.thread circle 0 off   (circle 0 when left out)", names: &[("circle", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("off", 0)], repeat: NO, text: NO };
const STANDARD: Form = Form { cmd: "fasteners.standard", example: "fasteners.standard name Washer row \"Part.1\"   or   fasteners.standard off   (the selected rows when row is left out)", names: &[("name", REST), ("off", 0), ("row", REST)], repeat: &["row"], text: &["name", "row"] };
const THREADFORM: Form = Form { cmd: "fasteners.threadform", example: "fasteners.threadform angle 90 row \"Bolt M8x30.1\"   (60 and the selected rows when left out)", names: &[("angle", 1), ("row", REST)], repeat: &["row"], text: &["row"] };

/// the commands that act on rows of the tree
pub(crate) fn row_form(cmd: &str) -> Option<&'static Form> {
    match cmd {
        "fasteners.standard" => Some(&STANDARD),
        "fasteners.threadform" => Some(&THREADFORM),
        _ => None,
    }
}

fn thread(args: &[String]) -> Result<Norm, String> {
    let f = &THREAD;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let c = given_or(&p, &mut o, "circle", "0");
    if p.has("off") {
        o.put("off", vec![]);
        return Ok(o.finish(f.cmd, format!("thread {c} off")));
    }
    let d = need(f, &p, "diameter", &mut o)?;
    let pi = need(f, &p, "pitch", &mut o)?;
    let mut pos = format!("thread {c} {d} {pi}");
    if let Some(l) = p.one("length") {
        o.put("length", vec![l.to_string()]);
        pos += &format!(" {l}");
    }
    Ok(o.finish(f.cmd, pos))
}

fn standard(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &STANDARD;
    let p = parse(f, args)?;
    let mut o = Out::new();
    only_one(f, &p, "name", "off")?;
    let word = if p.has("off") {
        o.put("off", vec![]);
        String::from("off")
    } else {
        text_need(f, &p, "name", "the name of the standard", &mut o).map_err(|e| format!("{e}; or off"))?
    };
    rows_sel(f, &p, c, &mut o, false, false)?;
    Ok(o.finish(f.cmd, format!("standard {word}")))
}

fn threadform(args: &[String], c: &Ctx) -> Result<Norm, String> {
    let f = &THREADFORM;
    let p = parse(f, args)?;
    let mut o = Out::new();
    let a = given_or(&p, &mut o, "angle", "60");
    rows_sel(f, &p, c, &mut o, false, false)?;
    Ok(o.finish(f.cmd, format!("threadform {a}")))
}

pub(crate) fn normalize(word: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    if let Some(part) = crate::addons::library::normalize(&super::LIBRARY, word, args) {
        return part;
    }
    match word {
        "fasteners.thread" => thread(args),
        "fasteners.standard" => standard(args, c),
        "fasteners.threadform" => threadform(args, c),
        "fasteners" => Err(format!("fasteners alone does nothing: name the part.\n{OPERATIONS}")),
        _ => match new_form(word, args) {
            Some(new) => Err(format!("{word}: this is a command of the fasteners add-on now, the old word is gone. It is: {new}")),
            None => Err(format!("{word} is not an operation of the fasteners add-on. The operations:\n{OPERATIONS}")),
        },
    }
}

/// a line with an old word in the new form; also from the form of before 0.0.35 (`bolt M8 30`)
pub(crate) fn new_form(word: &str, args: &[String]) -> Option<String> {
    let new = OLD_WORDS.iter().find(|w| w.0 == word)?.1;
    let size = |t: &str| t.strip_prefix(['M', 'm']).is_some_and(is_number);
    let order: &[&str] = match word {
        "bolt" | "countersunk" | "capscrew" | "stud" => &["size", "length"],
        "nut" | "washer" => &["size"],
        "thread" => &["circle", "diameter", "pitch", "length"],
        "threadform" => &["angle"],
        _ => &["name"],
    };
    let form = crate::addons::library::form_of(&super::LIBRARY, new).or(row_form(new)).unwrap_or(&THREAD);
    let named = |a: &String| form.names.iter().any(|n| n.0 == a || a.starts_with(&format!("{}=", n.0)));
    // `bolt thick`, `standard Washer`: bare values; anything that begins with a name is new
    let bare = args.first().is_some_and(|a| if word == "standard" { !named(a) } else { is_number(a) || size(a) });
    if !bare {
        return Some(format!("{new} {}", args.join(" ")).trim().to_string());
    }
    if word == "standard" {
        return Some(format!("{new} name {}", args.join(" ")));
    }
    let given = args.iter().zip(order).take_while(|(a, _)| is_number(a) || size(a)).count();
    let mut out = new.to_string();
    for (a, n) in args.iter().zip(order).take(given) {
        out += &format!(" {n} {a}");
    }
    let mut rest = &args[given..];
    if let Some(flag) = rest.first().filter(|r| matches!(r.as_str(), "thick" | "pt" | "off")) {
        out += &format!(" {flag}");
        rest = &rest[1..];
    }
    if !rest.is_empty() {
        out += &format!(" name {}", rest.join(" "));
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ctx() -> Ctx {
        Ctx { height: 40.0, part: Some(String::from("\"Part.1\"")), selected: vec![String::from("\"Part.1\"")], inside: false, fillet_tolerance: None }
    }
    fn pos(cmd: &str) -> String {
        crate::pairs::normalize(cmd, &ctx()).unwrap().map(|n| n.pos.split_whitespace().collect::<Vec<_>>().join(" ")).unwrap_or_else(|| String::from("-"))
    }
    fn err(cmd: &str) -> String {
        crate::pairs::normalize(cmd, &ctx()).err().unwrap_or_else(|| String::from("NO ERROR"))
    }

    #[test]
    fn the_words_read_to_the_text_of_the_core() {
        assert_eq!(pos("fasteners.thread circle 0 pitch 2.5 diameter 20 length 15"), "thread 0 20 2.5 15");
        assert_eq!(pos("fasteners.thread circle 0 off"), "thread 0 off");
        assert_eq!(pos("fasteners.standard name Washer"), "standard Washer");
        assert_eq!(pos("fasteners.threadform angle 90"), "threadform 90");
        assert_eq!(pos("fasteners.threadform"), "threadform 60");
        assert_eq!(pos("fasteners.bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9 from M8 name My bolt"), "library.part fasteners bolt \"M8\" 8 1.25 30 13 5.3 9 My bolt");
        assert_eq!(pos("fasteners.washer thickness 1.6 inside 8.4 outside 16"), "library.part fasteners washer \"-\" 8.4 16 1.6");
        assert!(err("fasteners.bolt size M8 diameter 9 length 30").contains("come from the library"));
        assert!(err("fasteners.bolt M8 30").contains("name value pairs"));
        assert!(err("fasteners").contains("fasteners.capscrew") && err("fasteners.xyz").contains("fasteners.nut"));
    }

    #[test]
    fn every_old_word_is_refused_with_its_new_form() {
        let it = |old: &str, new: &str| {
            let e = err(old);
            assert!(e.ends_with(&format!("It is: {new}")), "{old}: {e}");
            // a ribbon row or a macro line is rewritten to the same
            assert_eq!(crate::pairs::migrate_run(old), new);
            assert_ne!(crate::pairs::normalize(new, &ctx()).map(|n| n.is_some()), Ok(false), "{new}");
        };
        it("bolt size M8 length 30", "fasteners.bolt size M8 length 30");
        it("bolt M8 30 Mine", "fasteners.bolt size M8 length 30 name Mine");
        it("nut", "fasteners.nut");
        it("washer M8 thick", "fasteners.washer size M8 thick");
        it("countersunk size=M6 length=20", "fasteners.countersunk size=M6 length=20");
        it("capscrew size M6 length 16", "fasteners.capscrew size M6 length 16");
        it("stud M6 20 pt Pin", "fasteners.stud size M6 length 20 pt name Pin");
        it("thread 0 20 2.5", "fasteners.thread circle 0 diameter 20 pitch 2.5");
        it("thread circle 0 off", "fasteners.thread circle 0 off");
        it("threadform 90", "fasteners.threadform angle 90");
        it("standard Washer", "fasteners.standard name Washer");
        it("standard off row \"Part.1\"", "fasteners.standard off row \"Part.1\"");
        assert_eq!(crate::pairs::migrate_run("bolt M8 30; ui sketch.rect; ui new.standard"), "fasteners.bolt size M8 length 30; ui sketch.rect; ui fasteners.panel");
    }
}
