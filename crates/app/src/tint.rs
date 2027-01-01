// the TINT of the interface: hue, strength and accent turn the colours of the panels, ribbon,
// tree, lists, buttons, frames and text into new ones. Every derived colour keeps its lightness
// and its role (it is taken from the table of the theme: the dark one or the light one); only
// hue and saturation come from the tint. A colour the person set by hand in the settings file
// is never touched. Text must stay readable: after the tint a pair (text, its background) that
// falls under a contrast ratio of 4.5 gets its lightness moved until it reaches it.
//
// DERIVED by hue and strength (TINTED): colors.background (the start of view.background), ground_top, ground_middle, ground_bottom,
//   panel, tab_strip, button, text, text_dim, text_hidden, text_box, icon, grid, ribbon, captions,
//   tree, strip, frame, chosen.
// DERIVED by the accent (only when view.accent is not its starting value): colors.active_mark
//   (the accent itself), colors.highlight, colors.hover_face and colors.draft (hue and
//   saturation of the accent, their own lightness).
// LINES (view.lines, only when it is a color): edge, selected, sketch, helper_line,
//   plane, preview, section, size_set, thread_line are all painted in that one color.
// LEFT ALONE: warning, the sketch colors (sketch, preview, helper_line, plane,
//   size_set, section, section_face), the model colors (part_1..6, edge, selected, selected_last, hover_edge, measure,
//   thread, thread_line; active too, which is not drawn at all under one color for the lines) and the axes (axis_x red, axis_y green, axis_z blue).

pub const HUE0: f64 = 218.0;
pub const STRENGTH0: f64 = 50.0;
pub const ACCENT0: u32 = 0xffb020;
/// the saturation a colour has at strength 100 (at least; a colour that was more saturated keeps its own)
const SAT_MAX: f64 = 0.55;

pub const TINTED: [&str; 19] = [
    "colors.background", "colors.panel", "colors.tab_strip", "colors.button", "colors.text", "colors.text_dim", "colors.text_hidden", "colors.text_box", "colors.icon", "colors.grid",
    "colors.ribbon", "colors.captions", "colors.tree", "colors.strip", "colors.frame", "colors.chosen",
    "colors.ground_top", "colors.ground_middle", "colors.ground_bottom",
];
pub const ACCENTED: [&str; 4] = ["colors.active_mark", "colors.highlight", "colors.hover_face", "colors.draft"];

/// the lines of the drawing area that view.lines paints in ONE color when it is not "theme"
/// (the Print preset: black lines for a black-and-white printer); the axes and the bodies keep theirs
pub const LINES: [&str; 15] = [
    "colors.edge", "colors.selected", "colors.selected_last", "colors.sketch", "colors.drawing", "colors.sketch_front", "colors.sketch_back", "colors.helper_line", "colors.plane", "colors.preview", "colors.section", "colors.size_set", "colors.thread_line", "colors.helper_axis", "colors.helper_selected",
];

pub fn is_derived(key: &str) -> bool {
    TINTED.contains(&key) || ACCENTED.contains(&key)
}

/// the least contrast ratio of normal text, and of a mark that is no text
pub const TEXT_RATIO: f64 = 4.5;
pub const MARK_RATIO: f64 = 3.0;
/// text that is dim on purpose (hidden rows): it must still be seen
pub const HIDDEN_RATIO: f64 = 2.0;

#[derive(Clone, Copy, Debug)]
pub struct Tint {
    pub light: bool,
    pub hue: f64,
    pub strength: f64,
    pub accent: u32,
}

impl Tint {
    /// the starting tint: the tables of the themes are used as they are
    pub fn is_default(&self) -> bool {
        (self.hue - HUE0).abs() < 1e-9 && (self.strength - STRENGTH0).abs() < 1e-9 && self.accent == ACCENT0
    }
}

pub fn hsl(c: u32) -> (f64, f64, f64) {
    let f = |s: u32| ((c >> s) & 255) as f64 / 255.0;
    let (r, g, b) = (f(16), f(8), f(0));
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let l = (mx + mn) / 2.0;
    let d = mx - mn;
    if d < 1e-12 {
        return (HUE0, 0.0, l);
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = if mx == r { ((g - b) / d).rem_euclid(6.0) } else if mx == g { (b - r) / d + 2.0 } else { (r - g) / d + 4.0 };
    (h * 60.0, s.clamp(0.0, 1.0), l)
}

pub fn from_hsl(h: f64, s: f64, l: f64) -> u32 {
    let (s, l) = (s.clamp(0.0, 1.0), l.clamp(0.0, 1.0));
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let f = |v: f64| (((v + m).clamp(0.0, 1.0)) * 255.0 + 0.5) as u32;
    f(r) << 16 | f(g) << 8 | f(b)
}

pub fn to_linear(v: f64) -> f64 {
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

pub fn from_linear(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    if v <= 0.0031308 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    }
}

/// relative luminance (WCAG)
pub fn luminance(c: u32) -> f64 {
    let f = |s: u32| to_linear(((c >> s) & 255) as f64 / 255.0);
    0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0)
}

/// contrast ratio (WCAG): 1 .. 21
pub fn ratio(a: u32, b: u32) -> f64 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

/// the saturation of a colour under a strength (0..100): 0 grey, 50 as it is, 100 strongly tinted
fn saturation(s0: f64, strength: f64) -> f64 {
    let k = strength.clamp(0.0, 100.0);
    if k <= STRENGTH0 {
        s0 * k / STRENGTH0
    } else {
        s0 + (SAT_MAX - s0).max(0.0) * (k - STRENGTH0) / (100.0 - STRENGTH0)
    }
}

/// a colour of the theme under the tint: lightness kept, hue turned by the way the tint hue is
/// away from the starting hue, saturation from the strength
pub fn tinted(c: u32, hue: f64, strength: f64) -> u32 {
    if (hue - HUE0).abs() < 1e-9 && (strength - STRENGTH0).abs() < 1e-9 {
        return c;
    }
    let (h, s, l) = hsl(c);
    from_hsl(h + (hue - HUE0), saturation(s, strength), l)
}

/// moves the lightness of `c` away from `against` until the ratio is `need` (or no further)
pub fn push_contrast(c: u32, against: u32, need: f64) -> u32 {
    if ratio(c, against) >= need {
        return c;
    }
    let (h, s, mut l) = hsl(c);
    // away from the background: lighter on a dark one, darker on a light one (0.179: where black
    // and white give the same ratio)
    let up = luminance(against) < 0.179;
    let mut out = c;
    for _ in 0..400 {
        l = (l + if up { 0.0025 } else { -0.0025 }).clamp(0.0, 1.0);
        out = from_hsl(h, s, l);
        if ratio(out, against) >= need || l <= 0.0 || l >= 1.0 {
            break;
        }
    }
    out
}

/// every derived color (key, value) of a tint. `base(key)`: the color of the theme table;
/// `hand(key)`: the color the person set by hand (it wins and is never moved)
pub fn derive(t: &Tint, base: &dyn Fn(&str) -> u32, hand: &dyn Fn(&str) -> Option<u32>) -> Vec<(&'static str, u32)> {
    let mut out: Vec<(&'static str, u32)> = vec![];
    for k in TINTED {
        out.push((k, hand(k).unwrap_or_else(|| tinted(base(k), t.hue, t.strength))));
    }
    let get = |out: &Vec<(&'static str, u32)>, k: &str| out.iter().find(|d| d.0 == k).map_or_else(|| base(k), |d| d.1);
    let set = |out: &mut Vec<(&'static str, u32)>, k: &'static str, v: u32| {
        if let Some(d) = out.iter_mut().find(|d| d.0 == k) {
            d.1 = v;
        }
    };
    // text on its backgrounds: the text moves, the background stays
    let surfaces = ["colors.panel", "colors.tab_strip", "colors.button", "colors.text_box", "colors.ribbon", "colors.captions", "colors.tree", "colors.strip"];
    for fg in ["colors.text", "colors.text_dim", "colors.icon"] {
        if hand(fg).is_some() {
            continue;
        }
        let mut c = get(&out, fg);
        for bg in surfaces {
            c = push_contrast(c, get(&out, bg), TEXT_RATIO);
        }
        set(&mut out, fg, c);
    }
    if hand("colors.text_hidden").is_none() {
        let c = push_contrast(get(&out, "colors.text_hidden"), get(&out, "colors.panel"), HIDDEN_RATIO);
        set(&mut out, "colors.text_hidden", c);
    }
    // the marks of the accent
    let accented = t.accent != ACCENT0;
    let (ah, asat, _) = hsl(t.accent);
    let mark = match (hand("colors.active_mark"), accented) {
        (Some(c), _) => c,
        (None, true) => t.accent,
        (None, false) => base("colors.active_mark"),
    };
    let mut mark = mark;
    if hand("colors.active_mark").is_none() {
        for bg in ["colors.panel", "colors.tab_strip"] {
            mark = push_contrast(mark, get(&out, bg), MARK_RATIO);
        }
    }
    out.push(("colors.active_mark", mark));
    for k in ["colors.highlight", "colors.hover_face", "colors.draft"] {
        let c = match (hand(k), accented) {
            (Some(c), _) => c,
            (None, false) => base(k),
            (None, true) => {
                let (_, s0, l0) = hsl(base(k));
                from_hsl(ah, asat.min(s0), l0)
            }
        };
        out.push((k, c));
    }
    // text on the highlight (the selected page, the lit tool): the highlight moves
    if accented && hand("colors.highlight").is_none() {
        let text = get(&out, "colors.text");
        let h = get(&out, "colors.highlight");
        set_or_push(&mut out, "colors.highlight", push_contrast(h, text, TEXT_RATIO));
    }
    out
}

fn set_or_push(out: &mut Vec<(&'static str, u32)>, k: &'static str, v: u32) {
    match out.iter_mut().find(|d| d.0 == k) {
        Some(d) => d.1 = v,
        None => out.push((k, v)),
    }
}

/// #rrggbb (also without the hash) -> color
pub fn parse_hex(t: &str) -> Option<u32> {
    let h = t.trim().trim_start_matches('#');
    (h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit())).then(|| u32::from_str_radix(h, 16).ok()).flatten()
}

pub fn hex(c: u32) -> String {
    format!("#{:06x}", c & 0xffffff)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    /// every pair of a theme at a tint: (text-like key, background key, needed ratio)
    pub(crate) const PAIRS: &[(&str, &str, f64)] = &[
        ("colors.text", "colors.panel", TEXT_RATIO),
        ("colors.text", "colors.tab_strip", TEXT_RATIO),
        ("colors.text", "colors.button", TEXT_RATIO),
        ("colors.text", "colors.text_box", TEXT_RATIO),
        ("colors.text_dim", "colors.panel", TEXT_RATIO),
        ("colors.text_dim", "colors.tab_strip", TEXT_RATIO),
        ("colors.text_dim", "colors.button", TEXT_RATIO),
        ("colors.text_dim", "colors.text_box", TEXT_RATIO),
        ("colors.icon", "colors.panel", TEXT_RATIO),
        ("colors.icon", "colors.button", TEXT_RATIO),
        ("colors.icon", "colors.tab_strip", TEXT_RATIO),
        ("colors.text_hidden", "colors.panel", HIDDEN_RATIO),
        ("colors.active_mark", "colors.panel", MARK_RATIO),
        ("colors.active_mark", "colors.tab_strip", MARK_RATIO),
    ];

    fn settings(light: bool, hue: f64, strength: f64, accent: &str) -> Settings {
        let mut s = Settings::defaults();
        s.put_quiet("view.theme", if light { "light" } else { "dark" });
        s.put_quiet("view.tint_hue", &hue.to_string());
        s.put_quiet("view.tint_strength", &strength.to_string());
        s.put_quiet("view.accent", accent);
        s
    }

    /// the sweep: hue 0..360 step 30, strength 0, 50, 100, both themes, the starting accent and
    /// three others. Returns the worst ratio found per kind of pair, and prints it.
    #[test]
    fn contrast_holds_over_the_whole_sweep() {
        let mut worst = [(99.0f64, String::new()), (99.0, String::new()), (99.0, String::new())];
        for light in [false, true] {
            for accent in ["#ffb020", "#ff3030", "#30c0ff", "#20e060", "#ffffff", "#000000"] {
                for hue in (0..360).step_by(30) {
                    for strength in [0.0, 50.0, 100.0] {
                        let s = settings(light, hue as f64, strength, accent);
                        for (fg, bg, need) in PAIRS {
                            let r = ratio(s.color(fg), s.color(bg));
                            let slot = if *need == TEXT_RATIO { 0 } else if *need == MARK_RATIO { 1 } else { 2 };
                            if r < worst[slot].0 {
                                worst[slot] = (r, format!("{fg} on {bg}, light={light} hue={hue} strength={strength} accent={accent}"));
                            }
                            // the starting tint with the starting accent is the table as it is: no promise there
                            let identity = hue == 218 && strength == 50.0 && accent == "#ffb020";
                            assert!(r >= need - 1e-6 || identity, "{fg} on {bg}: ratio {r:.2} < {need}, light={light} hue={hue} strength={strength} accent={accent}");
                        }
                        // text on the highlight, when the accent moves the highlight
                        if accent != "#ffb020" {
                            let r = ratio(s.color("colors.text"), s.color("colors.highlight"));
                            assert!(r >= TEXT_RATIO - 1e-6, "text on highlight {r:.2}, light={light} hue={hue} strength={strength} accent={accent}");
                            if r < worst[0].0 {
                                worst[0] = (r, format!("text on highlight, light={light} hue={hue} strength={strength} accent={accent}"));
                            }
                        }
                    }
                }
            }
        }
        println!("worst text ratio {:.3}: {}", worst[0].0, worst[0].1);
        println!("worst mark ratio {:.3}: {}", worst[1].0, worst[1].1);
        println!("worst hidden-text ratio {:.3}: {}", worst[2].0, worst[2].1);
    }

    #[test]
    fn what_the_starting_tables_have_today() {
        // the pairs of the untouched themes: printed so that the report can say them
        for light in [false, true] {
            let s = settings(light, HUE0, STRENGTH0, "#ffb020");
            for (fg, bg, _) in PAIRS {
                println!("table light={light}: {fg} on {bg} = {:.2}", ratio(s.color(fg), s.color(bg)));
            }
            println!("table light={light}: text on highlight = {:.2}", ratio(s.color("colors.text"), s.color("colors.highlight")));
        }
    }

    #[test]
    fn the_starting_tint_changes_nothing() {
        for light in [false, true] {
            let a = settings(light, HUE0, STRENGTH0, "#ffb020");
            let mut b = Settings::defaults();
            b.put_quiet("view.theme", if light { "light" } else { "dark" });
            for (k, _, _) in Settings::all().filter(|d| d.0.starts_with("colors.")) {
                assert_eq!(a.color(k), b.color(k), "{k}");
            }
        }
        let s = settings(false, HUE0, STRENGTH0, "#ffb020");
        assert_eq!(s.color("colors.panel"), 0x2d313c);
        assert_eq!(settings(true, HUE0, STRENGTH0, "#ffb020").color("colors.panel"), 0xeceff3);
    }

    #[test]
    fn a_tint_changes_the_derived_colors_and_leaves_the_rest() {
        let plain = settings(false, HUE0, STRENGTH0, "#ffb020");
        let mut moved = settings(false, 30.0, 80.0, "#ffb020");
        for k in TINTED {
            assert_ne!(plain.color(k), moved.color(k), "{k} should change");
        }
        // lightness of the surfaces is kept (within rounding)
        for k in ["colors.panel", "colors.tab_strip", "colors.button", "colors.background"] {
            let (_, _, a) = hsl(plain.color(k));
            let (_, _, b) = hsl(moved.color(k));
            assert!((a - b).abs() < 0.01, "{k}: {a} {b}");
        }
        // the colors that stay
        for (k, _, _) in Settings::all().filter(|d| d.0.starts_with("colors.") && !is_derived(d.0)) {
            assert_eq!(plain.color(k), moved.color(k), "{k} must not change");
        }
        for k in ["colors.axis_x", "colors.axis_y", "colors.axis_z", "colors.part_1", "colors.part_3", "colors.edge"] {
            assert_eq!(plain.color(k), moved.color(k));
        }
        // a color set by hand wins
        moved.put_quiet("colors.panel", "#123456");
        assert_eq!(moved.color("colors.panel"), 0x123456);
        assert_ne!(moved.color("colors.button"), plain.color("colors.button"));
        // strength 0 is a neutral grey interface
        let grey = settings(false, 100.0, 0.0, "#ffb020");
        for k in TINTED {
            let c = grey.color(k);
            assert!((c >> 16 & 255) == (c >> 8 & 255) && (c >> 8 & 255) == (c & 255), "{k} {c:06x}");
        }
        // the accent moves the marks, not the surfaces
        let acc = settings(false, HUE0, STRENGTH0, "#30c0ff");
        assert_ne!(acc.color("colors.active_mark"), plain.color("colors.active_mark"));
        assert_ne!(acc.color("colors.highlight"), plain.color("colors.highlight"));
        assert_eq!(acc.color("colors.panel"), plain.color("colors.panel"));
    }
}
