// the table of the numbers of the INTERFACE: times, pick distances, sizes of panels, rows, handles, colours that are no
// setting of the look. The file settings/settings-numbers-gui.lua, the names `numbers.gui.<area>.<name>` of the command
// `set`, and the page Interface numbers of the settings window. The code reads a number with gn!(area.name), at the time
// it is used, so one that is put in counts at once. The geometry has a table of its own (numbers_file.rs).
//
// An entry here must change something when it is set, and numbers that belong together are ONE entry: what follows from
// it (the corner of the panels from their width) is computed, not written a second time.
use crate::app::App;
use crate::luaml::Value;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};

/// one number with what may be put into it
pub(crate) struct Entry {
    /// area.name
    pub(crate) name: &'static str,
    pub(crate) value: f64,
    pub(crate) unit: &'static str,
    pub(crate) least: f64,
    pub(crate) most: f64,
    pub(crate) about: &'static str,
    now: &'static AtomicU64,
}

impl Entry {
    pub(crate) fn now(&self) -> f64 {
        f64::from_bits(self.now.load(Ordering::Relaxed))
    }
    fn put(&self, v: f64) {
        self.now.store(v.to_bits(), Ordering::Relaxed);
    }
}

macro_rules! gn {
    ($area:ident . $name:ident) => {
        f64::from_bits($crate::gui_numbers::now::$area::$name.load(std::sync::atomic::Ordering::Relaxed))
    };
    ($area:ident . $name:ident, $type:ty) => {
        (f64::from_bits($crate::gui_numbers::now::$area::$name.load(std::sync::atomic::Ordering::Relaxed)) as $type)
    };
}

macro_rules! table {
    ($($area:ident $area_about:literal { $($name:ident = $value:literal, $unit:literal, $least:literal .. $most:literal, $about:literal;)* })*) => {
        /// the starting values, for constants (and for tests)
        #[allow(dead_code, non_upper_case_globals)]
        pub(crate) mod default {
            $(pub(crate) mod $area { $(pub(crate) const $name: f64 = $value as f64;)* })*
        }
        /// the numbers that count; read them with gn!
        #[allow(non_upper_case_globals)]
        pub(crate) mod now {
            $(pub(crate) mod $area { $(pub(crate) static $name: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(($value as f64).to_bits());)* })*
        }
        pub(crate) const AREAS: &[(&str, &str)] = &[$((stringify!($area), $area_about),)*];
        pub(crate) static ENTRIES: &[Entry] = &[$($(Entry {
            name: concat!(stringify!($area), ".", stringify!($name)),
            value: $value as f64,
            unit: $unit,
            least: $least as f64,
            most: $most as f64,
            about: $about,
            now: &now::$area::$name,
        },)*)*];
    };
}

table! {
    time "how long the program waits" {
        behind_look = 150, "ms", 10 .. 5000, "how often the window looks whether a calculation in the background is done";
        building_wait = 300, "ms", 0 .. 10000, "how long a click waits for a rebuild before the window goes on without it";
        building_look = 100, "ms", 10 .. 5000, "how often the window looks at a running rebuild";
        building_picture = 500, "ms", 0 .. 60000, "a rebuild that runs longer than this shows a half made picture";
        building_picture_spare = 20, "times", 0 .. 1000, "and a picture is made only after this many times what one picture costs";
        picture_rest = 180, "ms", 0 .. 5000, "how long after the last touch the fine picture of round faces is made";
        picture_look = 25, "ms", 1 .. 1000, "how often the window looks whether the fine picture is ready";
        drag_live = 120, "ms", 0 .. 10000, "a move slower than this is no longer followed live while dragging";
        glide_frame = 16, "ms", 1 .. 1000, "the time between two frames of a view that glides (view.zoom_seconds)";
        log_window = 500, "ms", 0 .. 10000, "how long the window rests before its new size is written into the log";
        mcp_look = 4000, "ms", 200 .. 50000, "a call of a language model that the window has not begun after this long is answered that it is busy";
        unfold_frame = 16, "ms", 1 .. 1000, "the time between two frames of the unfolding that plays";
        unfold_rest = 0.25, "part", 0 .. 10, "how long the played sheet rests when flat, as a part of one unfolding";
    }
    pick "the mouse: how near is near enough, and how picked things stand out" {
        arrow = 9.0, "px", 1 .. 100, "a click this near an arrow of a handle or the rod of a height takes it";
        knob = 14.0, "px", 1 .. 100, "a click this near the knob of a height or of a move takes it";
        body_edge = 1.0, "px", 0 .. 20, "how much thicker than other edges those of a picked body are, when no width is set";
        face_edge = 2.0, "px", 0 .. 20, "how much thicker than picked edges those round a picked face are";
        rim_edge = 3.5, "px", 0 .. 20, "how much thicker the rim under a picked edge is";
        edge_lift = 3.0, "px", 0 .. 100, "how far towards the eye a marked edge is drawn, so that its face does not hide it";
    }
    handle "the arrows that are dragged" {
        length = 64.0, "px", 20 .. 400, "the length of an arrow on the screen";
        disc_radius = 11.0, "px", 2 .. 60, "the radius of the disc at the foot";
        disc_thickness = 3.0, "px", 0 .. 30, "the thickness of that disc";
        shaft_radius = 3.2, "px", 0.5 .. 30, "the radius of the shaft";
        head_radius = 8.5, "px", 1 .. 60, "the radius of the head";
        head_length = 21.0, "px", 2 .. 120, "the length of the head";
        least_lean = 0.35, "part", 0.05 .. 0.95, "an arrow that points at the eye keeps at least this part of its length";
        grow = 1.12, "times", 1 .. 3, "an arrow under the mouse or held is this much larger";
        hover_colour = 0xffffff, "colour", 0 .. 0xffffff, "the colour mixed into an arrow under the mouse";
        hover_mix = 0.4, "part", 0 .. 1, "how much of it";
        held_colour = 0xffee99, "colour", 0 .. 0xffffff, "the colour mixed into an arrow that is held";
        held_mix = 0.55, "part", 0 .. 1, "how much of it";
        hidden_fade = 0.62, "part", 0 .. 1, "how far the hidden part of an arrow fades";
    }
    panel "the panels of the tools at the right edge" {
        width = 252.0, "px", 252 .. 600, "the width of the panel of a tool; the panels, the help and the field boxes move with it";
        code_width = 620.0, "px", 300 .. 1600, "the width of the panel with the code of a .cdc file";
        list_row = 18.0, "px", 16 .. 60, "the height of a line of the lists of edges and of array members";
        field_row = 24.0, "px", 22 .. 60, "the height of a line of fields";
        param_name_width = 112.0, "px", 70 .. 200, "where the fields of the parameters of a code begin: the room of their names";
        param_tip_width = 340.0, "px", 160 .. 900, "how wide the words beside the form of the parameters are";
        pull_row = 20.0, "px", 16 .. 60, "the height of a line of the lists in the panel of a pull";
        leans_shown = 5, "count", 1 .. 30, "how many leaning sides the panel of a pull lists";
        array_rows = 12, "count", 2 .. 60, "the most members the array panel lists at once";
        vase_rows = 10, "count", 2 .. 60, "the most rows the vase panel lists at once";
        drawing_field_width = 158.0, "px", 140 .. 400, "the width of the boxes of length and angle beside the mouse";
        drawing_field_row = 18.0, "px", 16 .. 60, "the height of a line in them";
        drawing_pair_label = 18.0, "px", 12 .. 40, "the room of the letters X and Y in their row on top of these boxes";
    }
    menu "menus, help and tables" {
        right_width = 220.0, "px", 160 .. 600, "the width of the menu of the right click";
        right_row = 28.0, "px", 18 .. 80, "the height of its rows";
        right_head = 22.0, "px", 18 .. 80, "the height of its heading";
        question_under = 120.0, "px", 24 .. 600, "how far under the bar the questions before something is lost stand, clear of the status line";
        card_width = 480.0, "px", 320 .. 900, "the width of the list of File > Open with its pictures";
        card_row = 84.0, "px", 56 .. 200, "the height of one file of it";
        card_picture = 72, "count", 32 .. 160, "the side of the small picture of what a file holds, pixels";
        card_big = 256, "count", 96 .. 512, "the side of the picture that stands beside the list for the file under the mouse, pixels";
        popup_rows = 24, "count", 4 .. 200, "the most rows a list that drops down shows";
        help_width = 440.0, "px", 240 .. 1000, "the width of the help of a panel; its lines are broken to fit";
        head_button = 20.0, "px", 14 .. 40, "the side of the buttons in the head of a panel: ok, cancel, help";
        table_editor_width = 340.0, "px", 300 .. 900, "the width of the form of a row of a table";
        table_list_width = 372.0, "px", 300 .. 900, "the least width of the list of a table";
        fillets_said = 200, "count", 1 .. 100000, "how many edges a list of edges says when no number is asked for";
        news_width = 680.0, "px", 320 .. 1400, "the width of the window What is new";
        news_row = 18.0, "px", 16 .. 40, "the height of a line of its text";
        news_head = 128.0, "px", 120 .. 240, "the height of its head: the sign, the name, the version";
        news_foot = 52.0, "px", 48 .. 120, "the height of its foot, where OK stands";
        news_sign = 96.0, "px", 32 .. 112, "the side of the sign of the program in it";
    }
    window "the parts of the window" {
        tree_least = 80.0, "px", 40 .. 240, "the narrowest the tree can be dragged";
        command_line = 22.0, "px", 18 .. 60, "the height of the command line";
        hints = 46.0, "px", 44 .. 100, "the height of the strip with the hints under the view";
        status_lines = 66.0, "px", 0 .. 200, "the room of the status lines over the view; Fit keeps it free";
        command_kept = 200, "count", 1 .. 100000, "how many typed commands are kept for the arrow keys";
        command_longest = 2000, "count", 80 .. 100000, "the most letters a typed command takes";
        settings_pages = 170.0, "px", 120 .. 400, "the width of the list of pages of the settings window";
        ribbon_tabs = 112.0, "px", 60 .. 300, "the width of the list of tabs on the page Ribbon";
        ribbon_icons = 12, "count", 1 .. 40, "how many icons stand in a row on that page";
        log_lines = 40, "lines", 1 .. 1000, "the end of the log that runlog says when no number is given";
    }
    ribbon "the bar of buttons" {
        names = 19.0, "px", 12 .. 40, "the height of the strip with the names of the groups";
        lettered = 14.0, "px", 12 .. 40, "the height of the word under a large icon";
        arrow = 10.0, "px", 6 .. 30, "the width of the arrow of a button that opens a list";
        corner = 12.0, "px", 8 .. 40, "the width of the small button in the corner of a group";
        strip_arrow = 14.0, "px", 8 .. 40, "the width of the arrows that scroll tabs that do not fit";
        scroll_step = 60.0, "px", 5 .. 600, "how far one notch of the wheel or one click of an arrow scrolls the tabs";
        tab_rows_overlap = 4.0, "px", 0 .. 12, "rows of tabs stand layout.tabs_height less this apart";
    }
    show "a show: a .cdc that plays the window (space ui)" {
        cursor_height = 24.0, "px", 12 .. 96, "the height of the drawn cursor";
        ring_radius = 26.0, "px", 8 .. 120, "the ring that spreads at a press";
        flash_seconds = 0.9, "s", 0.1 .. 5, "how long the ring and the name of the mouse button stay";
        speed = 1100.0, "px/s", 100 .. 10000, "how fast the cursor glides";
        glide_least = 0.35, "s", 0 .. 5, "the shortest glide";
        glide_most = 1.0, "s", 0.05 .. 10, "the longest glide";
        before_press = 0.2, "s", 0 .. 5, "the cursor rests on a thing before it presses";
        press_seconds = 0.15, "s", 0.01 .. 5, "how long a mouse button stays down";
        after_press = 0.3, "s", 0 .. 5, "a rest after a press";
        letter_seconds = 0.12, "s", 0.01 .. 2, "between two letters that are typed";
        after_command = 0.5, "s", 0 .. 10, "a rest after a command of the show";
        say_least = 1.2, "s", 0 .. 20, "the words of ui:say stand at least so long";
        say_letter = 0.04, "s", 0 .. 1, "and so much longer for each letter";
        words_width = 420.0, "px", 160 .. 1600, "the widest box of the words";
        line_width = 560.0, "px", 200 .. 1600, "the box with the line of the show that runs";
        steps_said = 10, "steps", 1 .. 500, "so many of the last steps are in the answer of lesson status";
    }
    look "how the window looks: plates that stand out, fields that lie in (colours: settings colors.*)" {
        plate_radius = 4, "px", 0 .. 16, "the round corners of buttons and fields";
        tab_radius = 5, "px", 0 .. 16, "the round upper corners of the tabs";
        window_radius = 6, "px", 0 .. 16, "the round corners of panels, menus and lists";
        tick_radius = 3, "px", 0 .. 16, "the round corners of tick boxes and small boxes";
        fall = 0.09, "part", 0 .. 1, "how much lighter a plate is at its top than in its middle, and darker at its bottom (dark theme)";
        ribbon_fall = 0.04, "part", 0 .. 1, "the same for the ground of the ribbon and of title strips";
        light_edge = 0.13, "part", 0 .. 1, "how much white is in the upper edge of what stands out";
        dark_edge = 0.5, "part", 0 .. 1, "how much black is in the line round it";
        under_light = 0.06, "part", 0 .. 1, "how strong the light line under a field and beside an engraved line is";
        rest = 0.05, "part", 0 .. 1, "how much lighter than the ribbon a tool at rest is";
        rest_edge = 0.28, "part", 0 .. 1, "how strong its edges are, as a part of those of a button";
        over = 0.1, "part", 0 .. 1, "how much lighter a thing becomes under the mouse";
        day_fall = 0.05, "part", 0 .. 1, "fall in the light theme";
        day_light_edge = 0.9, "part", 0 .. 1, "light_edge in the light theme";
        day_dark_edge = 0.3, "part", 0 .. 1, "dark_edge in the light theme";
        day_under_light = 0.7, "part", 0 .. 1, "under_light in the light theme";
        day_over = 0.55, "part", 0 .. 1, "over in the light theme";
        shadow = 12, "px", 0 .. 40, "how far the shadow of a panel, menu or list reaches";
        shadow_dark = 0.4, "part", 0 .. 1, "how dark it is at the edge";
        glow = 0.3, "part", 0 .. 1, "how strong the light round the field with the cursor is";
        off_fade = 0.55, "part", 0 .. 1, "how far a button that cannot be used now fades into its ground";
    }
    display "how the model is drawn" {
        surfaces_told = 12, "count", 1 .. 1000, "mesh.surfaces: how many patches the answer names, the largest first";
        surfaces_beside = 20000, "count", 0 .. 100000000, "mesh.surfaces: a larger mesh is looked through beside the window, the colours come when it is done";
        surfaces_legend = 210.0, "px", 150 .. 600, "how wide the list of the colours of mesh.surfaces is";
        surfaces_legend_up = 54.0, "px", 0 .. 400, "and how far it stands above the lower edge of the window";
        region_lift = 0.4, "px", 0 .. 5, "a filled region of a sketch lies this far before its plane, so that the face under it does not show through";
        small_mesh = 600, "count", 0 .. 10000000, "a body of fewer triangles is not thinned when it is far away";
        kept_triangles = 3000000, "count", 10000 .. 100000000, "how many triangles of fine pictures are kept in memory";
        ridge = 12.0, "px", 0 .. 200, "a round face narrower than this on the screen keeps its coarse picture";
        steep = 6.0, "times", 1 .. 100, "the steepest slope of depth of a plane seen nearly from its edge";
        name_inset = 5.0, "pixels", 0 .. 40, "from the lower left corner of the frame of a sketch to the name in it";
        name_bold = 0.5, "px", 0 .. 3, "the strokes of that name are this much wider than a thin line";
    }
}

pub(crate) fn find(name: &str) -> Option<&'static Entry> {
    ENTRIES.iter().find(|e| e.name == name)
}

pub(crate) const FILE: &str = "settings-numbers-gui.lua";
/// what stands before area.name in the name of a number
pub(crate) const PREFIX: &str = "numbers.gui.";

/// numbers of the flat ribbon of up to 0.0.99 pre 3 (its look now: numbers.gui.look.*), and the end of a show (now the
/// setting show.end_seconds)
const GONE: [&str; 5] = ["show.end_seconds", "ribbon.caption", "ribbon.lit_mix", "ribbon.over_mix", "ribbon.edge_mix"];

/// a number as it is written
pub(crate) fn shown(e: &Entry, v: f64) -> String {
    if e.unit == "colour" { format!("0x{:06x}", v as u32) } else { format!("{v}") }
}

// what may be put into an entry
fn check(e: &Entry, key: &str, v: f64) -> Result<f64, String> {
    let whole = matches!(e.unit, "count" | "ms" | "colour");
    if v >= e.least && v <= e.most && (!whole || v.fract() == 0.0) {
        Ok(v)
    } else {
        Err(format!("{key}: a {}number from {} to {}", if whole { "whole " } else { "" }, shown(e, e.least), shown(e, e.most)))
    }
}

fn parse(e: &Entry, key: &str, typed: &str) -> Result<f64, String> {
    let t = typed.trim();
    let v = match t.strip_prefix("0x").or_else(|| t.strip_prefix('#')) {
        Some(hex) => u32::from_str_radix(hex, 16).ok().map(f64::from),
        None => t.parse::<f64>().ok(),
    };
    check(e, key, v.ok_or_else(|| format!("{key}: a number; \"{t}\" is not one"))?)
}

/// the text of the settings file with the numbers that count now
pub(crate) fn text() -> String {
    let mut out = String::from(
        "-- the numbers of the interface: times, pick distances, sizes of panels, handles. area = { name = value }.\n\
         -- The same names are set from the command line: set numbers.gui.<area>.<name> <value>\n\
         -- A number that is taken out of this file is written again with its starting value at the next start.\n",
    );
    for (area, about) in AREAS {
        out.push_str(&format!("\n-- {about}\n{area} = {{\n"));
        for e in ENTRIES.iter().filter(|e| e.name.split('.').next() == Some(*area)) {
            let name = e.name.split('.').nth(1).unwrap_or("");
            out.push_str(&format!("  {name} = {}, -- {}: {} ({} to {})\n", shown(e, e.now()), e.unit, e.about, shown(e, e.least), shown(e, e.most)));
        }
        out.push_str("},\n");
    }
    out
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
        for (area, v) in &t.named {
            let Value::Table(inner) = v else {
                wrong.push(area.clone());
                continue;
            };
            for (name, v) in &inner.named {
                let key = format!("{area}.{name}");
                // numbers of earlier versions that are gone: dropped without a word
                if GONE.contains(&key.as_str()) {
                    continue;
                }
                match (find(&key), v) {
                    (Some(e), Value::Num(n)) if check(e, &key, *n).is_ok() => e.put(*n),
                    _ => wrong.push(key),
                }
            }
        }
        if !wrong.is_empty() {
            return Some(format!("{FILE}: no such number or out of its range: {}", wrong.join(", ")));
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

/// puts the number of this key in (`numbers.gui.…`) and, with `keep`, writes the file
pub(crate) fn store(dir: &Path, key: &str, typed: &str, keep: bool) -> Result<(), String> {
    let e = key.strip_prefix(PREFIX).and_then(find).ok_or_else(|| format!("there is no number {key} (the page Interface numbers of the settings window lists them all)"))?;
    e.put(parse(e, key, typed)?);
    if keep {
        write(dir, text())?;
    }
    Ok(())
}

/// `set numbers.gui.…`: with a value it is put in, without one it is said
pub(crate) fn word(app: &mut App, key: &str, value: &str) -> bool {
    let Some(e) = key.strip_prefix(PREFIX).and_then(find) else {
        app.note = format!("! set: there is no number {key} (the page Interface numbers of the settings window lists them all)");
        return false;
    };
    let old = shown(e, e.now());
    if value.is_empty() {
        app.note = format!("{key} = {old} {} (starting value {}): {}", e.unit, shown(e, e.value), e.about);
        return true;
    }
    let keep = !app.scripted && app.swin.files;
    let dir = crate::settings_window::dir_of(app);
    match store(&dir, key, value, keep) {
        Ok(()) => {
            app.note = format!("{key}: {old} -> {}", shown(e, e.now()));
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

    // (the numbers are one for the whole process: no test here changes one)
    #[test]
    fn the_file_holds_every_number_and_reads_back_the_same() {
        let t = crate::luaml::read(&text()).unwrap();
        let mut count = 0;
        for (area, v) in &t.named {
            let Value::Table(inner) = v else { panic!("{area}") };
            for (name, v) in &inner.named {
                let e = find(&format!("{area}.{name}")).unwrap();
                assert!(matches!(v, Value::Num(n) if *n == e.value), "{}", e.name);
                count += 1;
            }
        }
        assert_eq!(count, ENTRIES.len());
    }

    #[test]
    fn every_starting_value_is_in_its_range_and_what_is_outside_is_refused() {
        for e in ENTRIES {
            assert!(check(e, e.name, e.value).is_ok(), "{}", e.name);
            assert!(parse(e, e.name, &shown(e, e.value)) == Ok(e.value), "{}", e.name);
            assert!(check(e, e.name, e.most + 1.0).is_err() && check(e, e.name, e.least - 1.0).is_err(), "{}", e.name);
        }
    }

    // an entry that nothing reads would do nothing when it is set
    #[test]
    fn every_number_is_read_by_the_program() {
        fn sources(dir: &Path, out: &mut String) {
            for e in std::fs::read_dir(dir).unwrap() {
                let p = e.unwrap().path();
                let name = p.file_name().unwrap_or_default().to_string_lossy().into_owned();
                if p.is_dir() {
                    sources(&p, out);
                } else if name.ends_with(".rs") && !name.ends_with("tests.rs") && name != "gui_numbers.rs" {
                    let text = std::fs::read_to_string(&p).unwrap();
                    out.push_str(text.split("#[cfg(test)]\nmod ").next().unwrap_or(""));
                }
            }
        }
        let mut all = String::new();
        sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        let dead: Vec<&str> = ENTRIES.iter().map(|e| e.name).filter(|n| !all.contains(&format!("gn!({n})")) && !all.contains(&format!("gn!({n},"))).collect();
        assert!(dead.is_empty(), "read by nothing: {dead:?}");
    }
}

/// all numbers as they are now, and back again (a show may change them on its stage)
pub(crate) fn kept() -> Vec<f64> {
    ENTRIES.iter().map(Entry::now).collect()
}

pub(crate) fn put_back(all: &[f64]) {
    ENTRIES.iter().zip(all).for_each(|(e, v)| e.put(*v));
}
