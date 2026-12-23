// the parts of the fasteners library: the forms of their commands, how the row of a size gives
// their numbers, and the command lines that build their bodies.
use super::tables::{self as t, pitch_of};
use crate::addons::library::{Item, Made, Norma};
use crate::doc::{short, Print};
use crate::library::SizeRow;
use crate::pairs::{Form, EXACT, NO, REST};

const TEXT: &[&str] = &["size", "norm", "strength", "material", "coating", "from", "name"];

/// the numbers of a part this size may lack
fn need(r: &SizeRow, keys: &[&str], what: &str) -> Result<Vec<f64>, String> {
    keys.iter().map(|k| Some(r.n(k)).filter(|x| *x > 0.0).ok_or(format!("the library has no {what} of this size ({k} is missing)"))).collect()
}

/// half the diameter of the thread's core at the tip (the edge of the lead-in chamfer)
fn tip(d: f64, pitch: f64) -> f64 {
    d / 2.0 - pitch * 0.75
}

fn line(s: &str) -> String {
    s.to_string()
}

pub(crate) const ITEMS: &[Item] = &[BOLT, NUT, WASHER, COUNTERSUNK, CAPSCREW, STUD];

const fn norm(name: &'static str, flag: &'static str, offers: crate::library_edit::Kind) -> Norma {
    Norma { name, flag, offers }
}

// the origin lies under the head, the shank runs along +Z
const BOLT: Item = Item {
    form: Form {
        cmd: "fasteners.bolt",
        example: "fasteners.bolt size M8 length 30 name Mybolt   or   fasteners.bolt diameter 8 pitch 1.25 length 30 across_flats 13 head_height 5.3 hole 9   (size and length of the settings when left out)",
        names: &[("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("across_flats", 1), ("head_height", 1), ("hole", 1), ("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (EXACT, 0)],
        repeat: NO,
        text: TEXT,
    },
    numbers: &["diameter", "pitch", "length", "across_flats", "head_height", "hole"],
    flags: &[],
    from_row: &|lib, r, len, _| -> Made {
        let d = r.n("size");
        Ok((vec![d, pitch_of(lib, d)?, len, r.n("across_flats"), r.n("head_height"), r.n("hole")], format!("Bolt M{d}x{len}")))
    },
    label: &|v| format!("Bolt M{}x{}", short(v[0]), short(v[2])),
    lines: &|v| {
        Ok(vec![
            format!("ngon at 0 0 sides 6 across {} turn 30", v[3]),
            format!("extrude height {}", -v[4]),
            line("sketch add on 1 face bottom"),
            format!("circle at 0 0 radius {}", v[0] / 2.0),
            format!("extrude height {} add", v[2]),
            line("sketch cut on 1 face top"),
            format!("circle at 0 0 radius {}", v[3] * 0.465),
            line("conecut angle 30"),
            line("sketch cut on 2 face top"),
            format!("circle at 0 0 radius {}", tip(v[0], v[1])),
            line("conecut angle 45"),
            line("edit sketch 2"),
            format!("fasteners.thread circle 0 diameter {} pitch {}", v[0], v[1]),
            format!("hole diameter {} from 0 to {}", v[5], v[2]),
        ])
    },
    upright: false,
    finish: |doc, v| doc.print = Some(Print::Screw { d: v[0], pitch: v[1], length: v[2], head: 1, a: v[3], b: v[4], socket: [0.0; 2] }),
    bodies: None,
    says: "its origin lies under the head, the shank runs along +Z; it carries a negative body that cuts its hole into other parts",
    norms: &[norm("ISO 4017", "", t::OFFER_BOLT)],
};

const NUT: Item = Item {
    form: Form {
        cmd: "fasteners.nut",
        example: "fasteners.nut size M8 name Mynut   or   fasteners.nut diameter 8 pitch 1.25 across_flats 13 height 6.8   (size of the settings when left out)",
        names: &[("size", 1), ("diameter", 1), ("pitch", 1), ("across_flats", 1), ("height", 1), ("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (EXACT, 0)],
        repeat: NO,
        text: TEXT,
    },
    numbers: &["diameter", "pitch", "across_flats", "height"],
    flags: &[],
    from_row: &|lib, r, _, _| -> Made {
        let d = r.n("size");
        Ok((vec![d, pitch_of(lib, d)?, r.n("across_flats"), r.n("nut_height")], format!("Nut M{d}")))
    },
    label: &|v| format!("Nut M{}", short(v[0])),
    lines: &|v| {
        Ok(vec![
            format!("ngon at 0 0 sides 6 across {} turn 30", v[2]),
            format!("circle at 0 0 radius {}", (v[0] - v[1]) / 2.0),
            format!("extrude height {}", v[3]),
            line("sketch cut on 1 face top"),
            format!("circle at 0 0 radius {}", v[2] * 0.465),
            line("conecut angle 30"),
            line("sketch cut on 1 face bottom"),
            format!("circle at 0 0 radius {}", v[2] * 0.465),
            line("conecut angle 30"),
            line("edit sketch 1"),
            format!("fasteners.thread circle 0 diameter {} pitch {}", v[0], v[1]),
        ])
    },
    upright: false,
    finish: |doc, v| doc.print = Some(Print::Nut { d: v[0], pitch: v[1], across: v[2], height: v[3] }),
    bodies: None,
    says: "it lies on z = 0",
    norms: &[norm("ISO 4032", "", t::OFFER_NUT)],
};

const WASHER: Item = Item {
    form: Form {
        cmd: "fasteners.washer",
        example: "fasteners.washer size M8   or   fasteners.washer size M8 thick   or   fasteners.washer inside 8.4 outside 16 thickness 1.6",
        names: &[("size", 1), ("inside", 1), ("outside", 1), ("thickness", 1), ("thick", 0), ("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (EXACT, 0)],
        repeat: NO,
        text: TEXT,
    },
    numbers: &["inside", "outside", "thickness"],
    flags: &["thick"],
    from_row: &|_, r, _, flags| -> Made {
        let d = r.n("size");
        if flags.contains(&"thick") {
            let v = need(r, &["thick_washer_outside", "thick_washer_thickness"], "thick washer")?;
            return Ok((vec![r.n("washer_inside"), v[0], v[1]], format!("Thick washer M{d}")));
        }
        Ok((vec![r.n("washer_inside"), r.n("washer_outside"), r.n("washer_thickness")], format!("Washer M{d}")))
    },
    label: &|v| format!("Washer {}x{}x{}", short(v[0]), short(v[1]), short(v[2])),
    lines: &|v| Ok(vec![format!("circle at 0 0 radius {}", v[1] / 2.0), format!("circle at 0 0 radius {}", v[0] / 2.0), format!("extrude height {}", v[2])]),
    upright: false,
    finish: |_, _| {},
    bodies: None,
    says: "it lies on z = 0",
    norms: &[norm("ISO 7089", "", t::OFFER_WASHER), norm("DIN 7349", "thick", t::OFFER_THICK)],
};

// a turned body: the top of the head is z = 0, the cone and the shank run along +Z
const COUNTERSUNK: Item = Item {
    form: Form {
        cmd: "fasteners.countersunk",
        example: "fasteners.countersunk size M6 length 20   or   all the numbers by name (diameter, pitch, length, head_diameter, head_angle, ...)",
        names: &[
            ("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("head_diameter", 1), ("head_angle", 1), ("socket_across_flats", 1), ("socket_depth", 1), ("hole", 1),
            ("countersink_diameter", 1), ("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (EXACT, 0),
        ],
        repeat: NO,
        text: TEXT,
    },
    numbers: &["diameter", "pitch", "length", "head_diameter", "head_angle", "socket_across_flats", "socket_depth", "hole", "countersink_diameter"],
    flags: &[],
    from_row: &|lib, r, len, _| -> Made {
        let d = r.n("size");
        let v = need(r, &["countersunk_head", "countersunk_socket", "countersunk_socket_depth", "countersink"], "countersunk screw")?;
        Ok((vec![d, pitch_of(lib, d)?, len, v[0], 90.0, v[1], v[2], r.n("hole"), v[3]], format!("Countersunk screw M{d}x{len}")))
    },
    label: &|v| format!("Countersunk screw M{}x{}", short(v[0]), short(v[2])),
    lines: &|v| {
        let (r, rk, t) = (v[0] / 2.0, v[3] / 2.0, tip(v[0], v[1]));
        let k = (rk - r) / (v[4].to_radians() / 2.0).tan();
        if k <= 0.0 || k >= v[2] || t <= 0.0 {
            return Err(line("the head does not fit this length and diameter"));
        }
        Ok(vec![
            format!("poly points 0 0 {rk} 0 {r} {k} {r} {} {t} {} 0 {}", v[2] - (r - t), v[2], v[2]),
            line("revolve"),
            line("sketch cut origin 0 0 0 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1"),
            format!("ngon at 0 0 sides 6 across {} turn 0", v[5]),
            format!("extrude height {} cut", v[6]),
            format!("hole diameter {} from 0 to {} countersink_diameter {} countersink_angle {}", v[7], v[2], v[8], v[4]),
        ])
    },
    upright: true,
    finish: |doc, v| doc.print = Some(Print::Screw { d: v[0], pitch: v[1], length: v[2], head: 2, a: v[3], b: v[4], socket: [v[5], v[6]] }),
    bodies: None,
    says: "the top of its head is z = 0, the shank runs along +Z; it carries a negative body that cuts its hole and countersink into other parts",
    norms: &[norm("ISO 10642", "", t::OFFER_COUNTERSUNK)],
};

// the origin lies under the head
const CAPSCREW: Item = Item {
    form: Form {
        cmd: "fasteners.capscrew",
        example: "fasteners.capscrew size M6 length 16   or   all the numbers by name (diameter, pitch, length, head_diameter, ...)",
        names: &[
            ("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("head_diameter", 1), ("head_height", 1), ("socket_across_flats", 1), ("socket_depth", 1), ("hole", 1),
            ("counterbore_diameter", 1), ("counterbore_depth", 1), ("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (EXACT, 0),
        ],
        repeat: NO,
        text: TEXT,
    },
    numbers: &["diameter", "pitch", "length", "head_diameter", "head_height", "socket_across_flats", "socket_depth", "hole", "counterbore_diameter", "counterbore_depth"],
    flags: &[],
    from_row: &|lib, r, len, _| -> Made {
        let d = r.n("size");
        let v = need(r, &["cap_head", "cap_head_height", "cap_socket", "cap_socket_depth", "counterbore", "counterbore_depth"], "cap screw")?;
        Ok((vec![d, pitch_of(lib, d)?, len, v[0], v[1], v[2], v[3], r.n("hole"), v[4], v[5]], format!("Cap screw M{d}x{len}")))
    },
    label: &|v| format!("Cap screw M{}x{}", short(v[0]), short(v[2])),
    lines: &|v| {
        Ok(vec![
            format!("circle at 0 0 radius {}", v[3] / 2.0),
            format!("extrude height {}", -v[4]),
            line("sketch add on 1 face bottom"),
            format!("circle at 0 0 radius {}", v[0] / 2.0),
            format!("extrude height {} add", v[2]),
            line("sketch cut on 1 face top"),
            format!("ngon at 0 0 sides 6 across {} turn 0", v[5]),
            format!("extrude height {} cut", v[6]),
            line("sketch cut on 2 face top"),
            format!("circle at 0 0 radius {}", tip(v[0], v[1])),
            line("conecut angle 45"),
            line("edit sketch 2"),
            format!("fasteners.thread circle 0 diameter {} pitch {}", v[0], v[1]),
            format!("hole diameter {} from 0 to {} counterbore_diameter {} counterbore_depth {}", v[7], v[2], v[8], v[9]),
        ])
    },
    upright: false,
    finish: |doc, v| doc.print = Some(Print::Screw { d: v[0], pitch: v[1], length: v[2], head: 3, a: v[3], b: v[4], socket: [v[5], v[6]] }),
    bodies: None,
    says: "its origin lies under the head, the shank runs along +Z; it carries a negative body that cuts its hole into other parts",
    norms: &[norm("ISO 4762", "", t::OFFER_CAPSCREW)],
};

// the weld face is z = 0: the stud stands on the sheet it is welded to
const STUD: Item = Item {
    form: Form {
        cmd: "fasteners.stud",
        example: "fasteners.stud size M12 length 30   or   fasteners.stud size M6 length 20 pt",
        names: &[("size", 1), ("diameter", 1), ("pitch", 1), ("length", 1), ("collar_diameter", 1), ("collar_height", 1), ("thread_from", 1), ("pt", 0), ("norm", REST), ("strength", REST), ("material", REST), ("coating", REST), ("density", 1), ("from", 1), ("name", REST), (EXACT, 0)],
        repeat: NO,
        text: TEXT,
    },
    numbers: &["diameter", "pitch", "length", "collar_diameter", "collar_height", "thread_from"],
    flags: &["pt"],
    from_row: &|lib, r, len, flags| -> Made {
        let d = r.n("size");
        if flags.contains(&"pt") {
            let v = need(r, &["stud_pt_flange", "stud_pt_flange_height"], "weld stud of type PT")?;
            return Ok((vec![d, pitch_of(lib, d)?, len, v[0], v[1], v[1]], format!("Weld stud PT M{d}x{len}")));
        }
        let v = need(r, &["stud_collar", "stud_collar_height", "stud_thread_from"], "weld stud of type PD")?;
        Ok((vec![d, pitch_of(lib, d)?, len, v[0], v[1], v[2]], format!("Weld stud M{d}x{len}")))
    },
    label: &|v| format!("Weld stud M{}x{}", short(v[0]), short(v[2])),
    lines: &|v| {
        Ok(vec![
            format!("circle at 0 0 radius {}", v[3] / 2.0),
            format!("extrude height {}", v[4]),
            line("sketch add on 1 face top"),
            format!("circle at 0 0 radius {}", v[0] / 2.0),
            format!("extrude height {} add", v[2] - v[4]),
            line("sketch cut on 2 face top"),
            format!("circle at 0 0 radius {}", tip(v[0], v[1])),
            line("conecut angle 45"),
            line("edit sketch 2"),
            format!("fasteners.thread circle 0 diameter {} pitch {} length {}", v[0], v[1], (v[2] - v[5].max(v[4])).max(v[1])),
        ])
    },
    upright: false,
    finish: |_, _| {},
    bodies: None,
    says: "its weld face is z = 0, it stands along +Z; it cuts no hole",
    norms: &[norm("ISO 13918", "", t::OFFER_STUD)],
};
