// the table of the magic numbers of the geometry (numbers.rs of the kernel and of the solver) as the program sees it: the
// file settings/settings-numbers-geometry.lua, the names `numbers.geometry.<class>.<meaning>.<place>` of the command `set`,
// and the numbers of the program itself, read with num!(class.meaning.place) from the table of the kernel.
// A number counts from the moment it is put in; what is made already is not made again.
use crate::app::App;
use crate::luaml::{Table, Value};
use cadaster_kernel::numbers as table;
use std::path::Path;

macro_rules! num {
    ($class:ident . $meaning:ident . $place:ident) => {
        cadaster_kernel::numbers::now().$class.$meaning.$place.get()
    };
}

macro_rules! int {
    ($class:ident . $meaning:ident . $place:ident) => {
        cadaster_kernel::numbers::Whole::of(cadaster_kernel::numbers::now().$class.$meaning.$place.get())
    };
    ($class:ident . $meaning:ident . $place:ident, $type:ty) => {
        cadaster_kernel::numbers::now().$class.$meaning.$place.get() as $type
    };
}

pub(crate) const FILE: &str = "settings-numbers-geometry.lua";
/// what stands before class.meaning.place in the name of a number
pub(crate) const PREFIX: &str = "numbers.geometry.";

/// a number as it is written: short, and read back to the same bits
pub(crate) fn shown(v: f64) -> String {
    // (counts and other whole numbers as they are; the rest with an exponent)
    if v.fract() == 0.0 && v.abs() < 1e7 { format!("{v}") } else { format!("{v:e}") }
}

/// puts a number in, for the kernel and for the solver
fn put_in(name: &str, v: f64) -> bool {
    if table::find(name).is_some_and(|e| e.now().to_bits() == v.to_bits()) {
        return true;
    }
    let kernel = table::set(name, v);
    let solver = cadaster_sketch::numbers::set(name, v);
    // (answers that were kept were found with the numbers as they were)
    crate::once::forget();
    kernel || solver
}

/// which table of numbers counts for this thread: 0 that of the program, else that of a model (an answer found with one is no answer for
/// the other: once.rs, combining.rs, fillet.rs)
pub(crate) fn table_now() -> usize {
    table::scoped().map_or(0, |t| std::ptr::from_ref(t) as usize)
}

pub(crate) fn parse(name: &str, typed: &str) -> Result<f64, String> {
    match typed.trim().parse::<f64>() {
        Ok(v) if v.is_finite() && v >= 0.0 => Ok(v),
        _ => Err(format!("{name}: a number, 0 or more, such as 2e-5; \"{}\" is not one", typed.trim())),
    }
}

/// the text of the settings file with the numbers that count now
pub(crate) fn text() -> String {
    let mut out = String::from(
        "-- the magic numbers of the geometry: what counts as equal, zero or parallel, when an iteration stops.\n\
         -- class = { meaning = { place = value } }. The same names are set from the command line:\n\
         -- set numbers.geometry.<class>.<meaning>.<place> <value>\n\
         -- A number that is taken out of this file is written again with its starting value at the next start.\n",
    );
    out.push_str(TUNED);
    out.push('\n');
    let (mut class, mut meaning) = ("", "");
    for e in table::ENTRIES {
        let mut part = e.name.split('.');
        let (c, m, p) = (part.next().unwrap_or(""), part.next().unwrap_or(""), part.next().unwrap_or(""));
        if (c, m) != (class, meaning) && !meaning.is_empty() {
            out.push_str("  },\n");
        }
        if c != class {
            if !class.is_empty() {
                out.push_str("},\n");
            }
            out.push_str(&format!("\n-- {}\n{c} = {{\n", table::class_about(c)));
            meaning = "";
        }
        if m != meaning {
            out.push_str(&format!("  -- {} ({})\n  {m} = {{\n", e.about, e.unit));
        }
        (class, meaning) = (c, m);
        out.push_str(&format!("    {p} = {}, -- {}\n", shown(e.now()), format!("{}{}", e.place, from_zero(e.name))));
    }
    out.push_str("  },\n},\n");
    out
}

/// Starting values that were tuned in 0.0.99 (all follow from the precision of zero, built_with.rs): a file written before holds the old ones, as it
/// holds every number. One that is still at its old starting value was not chosen by anybody: it gets the new one
const FORMER: [(&str, f64); 10] = [
    ("length.same_point.boolean_snap", 1e-7),
    ("length.lies_on.boolean_snap", 1e-7),
    ("length.same_geometry.boolean_snap", 1e-7),
    ("length.contact.boolean_band", 4e-7),
    ("length.margin.boolean_band", 4e-7),
    ("length.same_point.boolean_touch_same", 1e-6),
    ("length.lies_on.boolean_touch_same", 1e-6),
    ("length.same_geometry.boolean_touch_same", 1e-6),
    ("length.contact.boolean_touch_same", 1e-6),
    ("samples.grid.boolean_cell", 4e-6),
];
/// what a file says that was written since then
const TUNED: &str = "-- starting values of 0.0.99";

/// names of 0.0.96 that nothing read: a file written then still holds them; they are left out without a word
const RETIRED: [&str; 5] = ["length.contact.fillet_over", "length.contact.lean_near", "length.contact.model_varies", "length.lies_on.fillet_on", "length.same_point.folded_eps"];

// the numbers of a read file; what is not understood is told
fn take(t: &Table, path: &str, tuned: bool, wrong: &mut Vec<String>) {
    for (k, v) in &t.named {
        let name = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
        match v {
            Value::Table(inner) => take(inner, &name, tuned, wrong),
            Value::Num(n) if !tuned && FORMER.iter().any(|f| f.0 == name && f.1 == *n) => {}
            Value::Num(n) if n.is_finite() && *n >= 0.0 && table::find(&name).is_some() => {
                put_in(&name, *n);
            }
            _ if RETIRED.contains(&name.as_str()) => {}
            _ => wrong.push(name),
        }
    }
}

/// reads the file in the folder settings and puts its numbers in; a file that is not there is written, and the numbers
/// that are new in this version are written into it. The answer says what was not understood (the file is then left as it is).
pub(crate) fn load(dir: &Path) -> Option<String> {
    let path = crate::places::settings_file(dir, FILE);
    let old = match std::fs::read_to_string(&path) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Some(format!("{FILE} cannot be read: {e}; the starting values are used and the file is left as it is")),
    };
    if let Some(old) = &old {
        let t = match crate::luaml::read(old) {
            Ok(t) => t,
            Err(e) => return Some(format!("{FILE}: {e}; the starting values are used and the file is left as it is")),
        };
        let mut wrong = vec![];
        take(&t, "", old.contains(TUNED), &mut wrong);
        if !wrong.is_empty() {
            return Some(format!("{FILE}: no such number or not a number of 0 or more: {}", wrong.join(", ")));
        }
    }
    let full = text();
    match old.as_deref() == Some(full.as_str()) {
        true => None,
        false => write(dir, full).err(),
    }
}

fn write(dir: &Path, full: String) -> Result<(), String> {
    let path = crate::places::settings_file(dir, FILE);
    std::fs::create_dir_all(crate::places::settings(dir))
        .and_then(|_| crate::keeping::write(path, full))
        .map_err(|e| format!("{FILE} not written: {e}"))
}

/// puts the number of this key in (`numbers.geometry.…`) and, with `keep`, writes the file
pub(crate) fn store(dir: &Path, key: &str, typed: &str, keep: bool) -> Result<(), String> {
    let name = key.strip_prefix(PREFIX).filter(|n| table::find(n).is_some()).ok_or_else(|| format!("there is no number {key} (the page Numbers of the settings window lists them all)"))?;
    put_in(name, parse(key, typed)?);
    if keep {
        write(dir, text())?;
    }
    Ok(())
}

/// how an entry follows from the precision of zero, in words
pub(crate) fn from_zero(name: &str) -> String {
    table::of_zero(name).map_or(String::new(), |d| format!(", from the precision of zero x {}, at least {}", d.factor, shown(d.floor)))
}

/// `set numbers.…`: with a value it is put in, without one it is said
pub(crate) fn word(app: &mut App, key: &str, value: &str) -> bool {
    let Some(e) = key.strip_prefix(PREFIX).and_then(table::find) else {
        app.note = format!("! set: there is no number {key} (the page Numbers of the settings window lists them all)");
        return false;
    };
    let old = shown(e.now());
    if value.is_empty() {
        app.note = format!("{key} = {old} {} (starting value {}{}): {}; read in {}", e.unit, shown(e.value), from_zero(e.name), e.about, e.place);
        return true;
    }
    let keep = !app.scripted && app.swin.files;
    let dir = crate::settings_window::dir_of(app);
    match store(&dir, key, value, keep) {
        Ok(()) => {
            crate::built_with::typed(app, key);
            app.note = format!("{key}: {old} -> {}", shown(e.now()));
            true
        }
        Err(why) => {
            app.note = format!("! {why}");
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_from_before_the_tuning_gets_the_new_starting_values() {
        let full = text();
        let old = full.replace(TUNED, "--").replace("boolean_snap = 1e-5", "boolean_snap = 1e-7");
        assert_ne!(old, full);
        let mut wrong = vec![];
        take(&crate::luaml::read(&old).unwrap(), "", old.contains(TUNED), &mut wrong);
        assert!(wrong.is_empty() && table::changed().is_empty(), "{wrong:?} {:?}", table::changed());
        for f in FORMER {
            assert!(table::of_zero(f.0).is_some() && table::find(f.0).unwrap().value != f.1, "{}", f.0);
        }
    }

    // (the numbers are one for the whole process: no test changes one that another test reads)
    #[test]
    fn the_file_holds_every_number_and_reads_back_to_the_same_bits() {
        let full = text();
        let t = crate::luaml::read(&full).unwrap();
        let mut count = 0;
        for (c, v) in &t.named {
            let Value::Table(meanings) = v else { panic!("{c}") };
            for (m, v) in &meanings.named {
                let Value::Table(places) = v else { panic!("{c}.{m}") };
                for (p, v) in &places.named {
                    let e = table::find(&format!("{c}.{m}.{p}")).unwrap();
                    assert!(matches!(v, Value::Num(n) if n.to_bits() == e.value.to_bits()), "{}", e.name);
                    count += 1;
                }
            }
        }
        assert_eq!(count, table::ENTRIES.len());
    }

    #[test]
    fn a_number_is_set_and_said_from_the_command_line() {
        let mut a = App::new(crate::settings::Settings::defaults());
        let key = "numbers.geometry.length.same_point.geom_tol";
        a.script(&format!("set {key} 0.0000001; set {key}")).unwrap();
        assert!(a.note.contains("= 1e-7 mm"), "{}", a.note);
        // (a script goes on after a refusal; the line says it)
        for wrong in [format!("set {key} -1"), String::from("set numbers.geometry.none 1")] {
            a.script(&wrong).unwrap();
            assert!(a.note.starts_with('!'), "{}", a.note);
        }
    }
}

/// all numbers as they are now, and back again (a show may change them on its stage)
pub(crate) fn kept() -> Vec<(&'static str, f64)> {
    table::ENTRIES.iter().map(|e| (e.name, e.now())).collect()
}

pub(crate) fn put_back(all: &[(&'static str, f64)]) {
    for (name, v) in all {
        put_in(name, *v);
    }
}
