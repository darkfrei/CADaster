// the libraries of the program: LuaML files (luaml.rs) in the folder "library" next to the program.
// For now one: the sheet material, one row per thickness with its bending numbers.
// A file that is missing is written with the rows below; change it with any editor.

/// one thickness of sheet
#[derive(Clone, Copy, Debug)]
pub struct SheetRow {
    pub t: f64,
    /// the inside radius of a bend
    pub r: f64,
    /// where the fibre lies that keeps its length in a bend, counted from the inside, as a
    /// part of the thickness (0.5 = the middle). None: from the formula (see k_of)
    pub k: Option<f64>,
}

/// the sizes of the standard parts of one thread size, in mm
#[derive(Clone, Debug)]
pub struct Fastener {
    /// the nominal diameter of the thread (20 for M20)
    pub d: f64,
    /// the hexagon of bolt head and nut, across flats
    pub across: f64,
    pub head: f64,
    pub nut: f64,
    /// the washer: inside, outside, thickness
    pub washer: [f64; 3],
    /// the hole a bolt of this size gets in other parts
    pub hole: f64,
    /// every number of the row by its name (the parts a size may lack are read from here)
    pub all: std::collections::HashMap<String, f64>,
}

pub const FASTENER_FILE: &str = "\
--[[
  CADaster library: metric fasteners.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per thread size, numbers in mm; a size that lacks a group of numbers does not
  have that part. The pitch comes from thread-metric.lua.
    size                                the nominal thread diameter (20 = M20)
    across_flats, head_height           hexagon bolt, ISO 4017 / 4014 (DIN 933 has 17, 19,
                                        22 across flats for M10, M12, M14)
    nut_height                          hexagon nut, ISO 4032
    washer_inside, _outside, _thickness plain washer, ISO 7089
    thick_washer_outside, _thickness    thick washer, DIN 7349 (same hole as the plain one)
    hole                                the hole a screw gets in other parts, ISO 273 medium
    countersunk_head, _socket, _socket_depth   countersunk screw with hexagon socket,
                                        ISO 10642 (the head diameter is the theoretical
                                        one, the sharp cone of 90 degrees)
    countersink                         its countersink in the part, DIN 74 form F
    cap_head, cap_head_height, cap_socket, cap_socket_depth   socket head cap screw, ISO 4762
    counterbore, counterbore_depth      its counterbore, DIN 974-1 series 1
    stud_collar, stud_collar_height     weld stud for drawn arc welding, ISO 13918 type PD,
    stud_thread_from                    as it stands after welding: the weld collar on the
                                        sheet and the height where the thread begins.
                                        Stock lengths (M12): 25 30 35 40 45 50 60 70.
    stud_pt_flange, _height             weld stud with tip ignition, ISO 13918 type PT (M3 to M8)

  Where the numbers come from: docs/research-fasteners.md (2026-12-20). Supplier
  catalogues and standard previews, most values in two sources; the standards themselves
  were not read. One source only or in doubt: M14 head height 8.8, M3 counterbore 6.5,
  M14 counterbore, the M20 stud, all PT flanges but M3, the PT flange height (0.7 to 1.4).
  DIN 7349 M4 and M10: one supplier table gives thickness 2 and hole 11.

  In the program:  bolt M20 60 | nut M20 | washer M20 | washer M20 thick |
                   countersunk M6 20 | capscrew M6 16 | stud M12 30 | stud M6 20 pt
]]

fasteners = {
  { size = 3, across_flats = 5.5, head_height = 2, nut_height = 2.4, washer_inside = 3.2, washer_outside = 7, washer_thickness = 0.5, hole = 3.4, thick_washer_outside = 9, thick_washer_thickness = 1, countersunk_head = 6.72, countersunk_socket = 2, countersunk_socket_depth = 1.1, countersink = 6.9, cap_head = 5.5, cap_head_height = 3, cap_socket = 2.5, cap_socket_depth = 1.3, counterbore = 6.5, counterbore_depth = 3.4, stud_pt_flange = 4.5, stud_pt_flange_height = 1 },
  { size = 4, across_flats = 7, head_height = 2.8, nut_height = 3.2, washer_inside = 4.3, washer_outside = 9, washer_thickness = 0.8, hole = 4.5, thick_washer_outside = 12, thick_washer_thickness = 1.6, countersunk_head = 8.96, countersunk_socket = 2.5, countersunk_socket_depth = 1.5, countersink = 9.2, cap_head = 7, cap_head_height = 4, cap_socket = 3, cap_socket_depth = 2, counterbore = 8, counterbore_depth = 4.4, stud_pt_flange = 5.5, stud_pt_flange_height = 1 },
  { size = 5, across_flats = 8, head_height = 3.5, nut_height = 4.7, washer_inside = 5.3, washer_outside = 10, washer_thickness = 1, hole = 5.5, thick_washer_outside = 15, thick_washer_thickness = 2, countersunk_head = 11.2, countersunk_socket = 3, countersunk_socket_depth = 1.9, countersink = 11.5, cap_head = 8.5, cap_head_height = 5, cap_socket = 4, cap_socket_depth = 2.5, counterbore = 10, counterbore_depth = 5.4, stud_pt_flange = 6.5, stud_pt_flange_height = 1 },
  { size = 6, across_flats = 10, head_height = 4, nut_height = 5.2, washer_inside = 6.4, washer_outside = 12, washer_thickness = 1.6, hole = 6.6, thick_washer_outside = 17, thick_washer_thickness = 3, countersunk_head = 13.44, countersunk_socket = 4, countersunk_socket_depth = 2.2, countersink = 13.7, cap_head = 10, cap_head_height = 6, cap_socket = 5, cap_socket_depth = 3, counterbore = 11, counterbore_depth = 6.4, stud_collar = 8.5, stud_collar_height = 3.5, stud_thread_from = 9, stud_pt_flange = 7.5, stud_pt_flange_height = 1 },
  { size = 8, across_flats = 13, head_height = 5.3, nut_height = 6.8, washer_inside = 8.4, washer_outside = 16, washer_thickness = 1.6, hole = 9, thick_washer_outside = 21, thick_washer_thickness = 4, countersunk_head = 17.92, countersunk_socket = 5, countersunk_socket_depth = 3, countersink = 18.3, cap_head = 13, cap_head_height = 8, cap_socket = 6, cap_socket_depth = 4, counterbore = 15, counterbore_depth = 8.6, stud_collar = 10, stud_collar_height = 3.5, stud_thread_from = 9, stud_pt_flange = 9.0, stud_pt_flange_height = 1 },
  { size = 10, across_flats = 16, head_height = 6.4, nut_height = 8.4, washer_inside = 10.5, washer_outside = 20, washer_thickness = 2, hole = 11, thick_washer_outside = 25, thick_washer_thickness = 4, countersunk_head = 22.4, countersunk_socket = 6, countersunk_socket_depth = 3.6, countersink = 22.7, cap_head = 16, cap_head_height = 10, cap_socket = 8, cap_socket_depth = 5, counterbore = 18, counterbore_depth = 10.6, stud_collar = 12.5, stud_collar_height = 4, stud_thread_from = 9.5 },
  { size = 12, across_flats = 18, head_height = 7.5, nut_height = 10.8, washer_inside = 13, washer_outside = 24, washer_thickness = 2.5, hole = 13.5, thick_washer_outside = 30, thick_washer_thickness = 6, countersunk_head = 26.88, countersunk_socket = 8, countersunk_socket_depth = 4.3, countersink = 27.2, cap_head = 18, cap_head_height = 12, cap_socket = 10, cap_socket_depth = 6, counterbore = 20, counterbore_depth = 12.6, stud_collar = 15.5, stud_collar_height = 4.5, stud_thread_from = 11.5 },
  { size = 14, across_flats = 21, head_height = 8.8, nut_height = 12.8, washer_inside = 15, washer_outside = 28, washer_thickness = 2.5, hole = 15.5, thick_washer_outside = 36, thick_washer_thickness = 6, cap_head = 21, cap_head_height = 14, cap_socket = 12, cap_socket_depth = 7, counterbore = 24, counterbore_depth = 14.6 },
  { size = 16, across_flats = 24, head_height = 10, nut_height = 14.8, washer_inside = 17, washer_outside = 30, washer_thickness = 3, hole = 17.5, thick_washer_outside = 40, thick_washer_thickness = 6, countersunk_head = 33.6, countersunk_socket = 10, countersunk_socket_depth = 4.8, countersink = 34.0, cap_head = 24, cap_head_height = 16, cap_socket = 14, cap_socket_depth = 8, counterbore = 26, counterbore_depth = 16.6, stud_collar = 19.5, stud_collar_height = 6, stud_thread_from = 13.5 },
  { size = 20, across_flats = 30, head_height = 12.5, nut_height = 18, washer_inside = 21, washer_outside = 37, washer_thickness = 3, hole = 22, thick_washer_outside = 44, thick_washer_thickness = 8, countersunk_head = 40.32, countersunk_socket = 12, countersunk_socket_depth = 5.6, countersink = 40.7, cap_head = 30, cap_head_height = 20, cap_socket = 17, cap_socket_depth = 10, counterbore = 33, counterbore_depth = 20.6, stud_collar = 24.5, stud_collar_height = 7, stud_thread_from = 15.5 },
  { size = 24, across_flats = 36, head_height = 15, nut_height = 21.5, washer_inside = 25, washer_outside = 44, washer_thickness = 4, hole = 26, thick_washer_outside = 50, thick_washer_thickness = 10, cap_head = 36, cap_head_height = 24, cap_socket = 19, cap_socket_depth = 12, counterbore = 40, counterbore_depth = 24.8 },
  { size = 30, across_flats = 46, head_height = 18.7, nut_height = 25.6, washer_inside = 31, washer_outside = 56, washer_thickness = 4, hole = 33, thick_washer_outside = 68, thick_washer_thickness = 10 },
}
";

fn read_fasteners(text: &str) -> Result<Vec<Fastener>, String> {
    let root = crate::luaml::read(text)?;
    let rows = root.table("fasteners").ok_or("the table fasteners = { ... } is missing")?;
    let mut out = vec![];
    for (n, v) in rows.list.iter().enumerate() {
        let crate::luaml::Value::Table(row) = v else { continue };
        let get = |k: &str| row.num(k).filter(|x| x.is_finite() && *x > 0.0).ok_or(format!("row {}: {k} is missing or not above 0", n + 1));
        out.push(Fastener {
            d: get("size")?,
            across: get("across_flats")?,
            head: get("head_height")?,
            nut: get("nut_height")?,
            washer: [get("washer_inside")?, get("washer_outside")?, get("washer_thickness")?],
            hole: get("hole")?,
            all: row.named.iter().filter_map(|(k, v)| match v {
                crate::luaml::Value::Num(x) => Some((k.clone(), *x)),
                _ => None,
            }).collect(),
        });
    }
    out.sort_by(|a, b| a.d.total_cmp(&b.d));
    Ok(out)
}

pub struct Library {
    pub material: String,
    pub sheet: Vec<SheetRow>,
    /// metric threads: nominal diameter and pitch of the coarse series
    pub threads: Vec<(f64, f64)>,
    /// standard parts by thread size, smallest first
    pub fasteners: Vec<Fastener>,
    pub problem: Option<String>,
}

/// the K of a bend when the library gives none: the rule of DIN 6935,
/// k = 0.65 + 0.5 lg(r / s), at most 1, and K = k / 2 (the DIN k counts in half thicknesses)
pub fn k_of(r: f64, t: f64) -> f64 {
    ((0.65 + 0.5 * (r / t).max(1e-9).log10()).clamp(0.0, 1.0)) / 2.0
}

pub const SHEET_FILE: &str = "\
--[[
  CADaster library: sheet material.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per thickness, numbers in mm:
    thickness
    inside_radius    the radius a bend gets on its inside
    k_factor         where the fibre lies that keeps its length in a bend, counted from the
                     inside, as a part of the thickness (0.5 = the middle). This is the K of
                     SolidWorks, FreeCAD, Fusion. The k of DIN 6935 is twice this number.
                     \"auto\" = the rule of DIN 6935:  K = (0.65 + 0.5 lg(radius/thickness)) / 2
    v_die            the usual width of the die for air bending (not used yet, for warnings)
    smallest_flange  the shortest leg that can be bent, about 0.7 x v_die (not used yet)
    checked          true  = you have entered the numbers of your own shop
                     false = starting values from general tables: the radius is 1 x thickness
                             up to 6 mm, and for 8 mm and more 2 x thickness is only a guess
                             (no data found). See docs/research-sheet-bending.md.

  The flat length of a bent part is: all straight parts + for every bend
    angle x (inside_radius + k_factor x thickness)
]]

material = \"Steel S235\"

sheets = {
  { thickness = 1,  inside_radius = 1,  k_factor = \"auto\", v_die = 8,  smallest_flange = 6,  checked = false },
  { thickness = 2,  inside_radius = 2,  k_factor = \"auto\", v_die = 12, smallest_flange = 9,  checked = false },
  { thickness = 3,  inside_radius = 3,  k_factor = \"auto\", v_die = 16, smallest_flange = 12, checked = false },
  { thickness = 4,  inside_radius = 4,  k_factor = \"auto\", v_die = 24, smallest_flange = 17, checked = false },
  { thickness = 5,  inside_radius = 5,  k_factor = \"auto\", v_die = 30, smallest_flange = 21, checked = false },
  { thickness = 6,  inside_radius = 6,  k_factor = \"auto\", v_die = 40, smallest_flange = 28, checked = false },
  { thickness = 8,  inside_radius = 16, k_factor = \"auto\", v_die = 60, smallest_flange = 42, checked = false },
  { thickness = 10, inside_radius = 20, k_factor = \"auto\", v_die = 60, smallest_flange = 42, checked = false },
  { thickness = 12, inside_radius = 24, k_factor = \"auto\", v_die = 80, smallest_flange = 56, checked = false },
  { thickness = 15, inside_radius = 30, k_factor = \"auto\", checked = false },
  { thickness = 20, inside_radius = 40, k_factor = \"auto\", checked = false },
  { thickness = 25, inside_radius = 50, k_factor = \"auto\", checked = false },
  { thickness = 30, inside_radius = 60, k_factor = \"auto\", checked = false },
  -- more rows are fine, for example:
  -- { thickness = 1.5, inside_radius = 1.5, k_factor = 0.33, v_die = 12, smallest_flange = 9, checked = true },
}
";

pub const THREAD_FILE: &str = "\
--[[
  CADaster library: metric threads (ISO coarse series).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size: the nominal diameter and the pitch, in mm.
  A thread tag on a cylinder takes the row whose diameter is the diameter of the
  cylinder; on a hole the row whose core hole (diameter - pitch) is the diameter of the hole.
  Add fine threads as rows of their own, for example { diameter = 20, pitch = 1.5 }:
  the first row that fits is taken.
]]

threads = {
  { diameter = 1.6, pitch = 0.35 },
  { diameter = 2,   pitch = 0.4 },
  { diameter = 2.5, pitch = 0.45 },
  { diameter = 3,   pitch = 0.5 },
  { diameter = 4,   pitch = 0.7 },
  { diameter = 5,   pitch = 0.8 },
  { diameter = 6,   pitch = 1 },
  { diameter = 8,   pitch = 1.25 },
  { diameter = 10,  pitch = 1.5 },
  { diameter = 12,  pitch = 1.75 },
  { diameter = 14,  pitch = 2 },
  { diameter = 16,  pitch = 2 },
  { diameter = 18,  pitch = 2.5 },
  { diameter = 20,  pitch = 2.5 },
  { diameter = 22,  pitch = 2.5 },
  { diameter = 24,  pitch = 3 },
  { diameter = 27,  pitch = 3 },
  { diameter = 30,  pitch = 3.5 },
  { diameter = 36,  pitch = 4 },
  { diameter = 42,  pitch = 4.5 },
  { diameter = 48,  pitch = 5 },
}
";

fn read_threads(text: &str) -> Result<Vec<(f64, f64)>, String> {
    let root = crate::luaml::read(text)?;
    let rows = root.table("threads").ok_or("the table threads = { ... } is missing")?;
    let mut out = vec![];
    for v in &rows.list {
        if let crate::luaml::Value::Table(row) = v {
            if let (Some(d), Some(p)) = (row.num("diameter").filter(|d| *d > 0.0), row.num("pitch").filter(|p| *p > 0.0)) {
                out.push((d, p));
            }
        }
    }
    Ok(out)
}

impl Library {
    /// the metric thread of a cylinder (outside) or a hole (inside) of this diameter:
    /// nominal diameter and pitch
    pub fn thread_for(&self, diameter: f64, inside: bool) -> Option<(f64, f64)> {
        let fits = |x: f64| (x - diameter).abs() <= 0.05 + diameter * 0.01;
        self.threads.iter().copied().find(|(d, p)| fits(if inside { d - p } else { *d })).or_else(|| self.threads.iter().copied().find(|(d, _)| fits(*d)))
    }

    /// "bolt M20 60", "nut M20", "washer M20" written out with every size from the
    /// library, as the project keeps it; None: not such a short command
    pub fn standard(&self, cmd: &str) -> Option<Result<String, String>> {
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let kind = *w.first().filter(|k| matches!(**k, "bolt" | "nut" | "washer" | "countersunk" | "capscrew" | "stud"))?;
        let size = w.get(1)?.strip_prefix(['M', 'm'])?;
        let Some(d) = size.replace(',', ".").parse::<f64>().ok() else { return Some(Err(format!("not a thread size: {}", w[1]))) };
        let Some(f) = self.fasteners.iter().find(|f| (f.d - d).abs() < 1e-9) else {
            let have: Vec<String> = self.fasteners.iter().map(|f| format!("M{}", f.d)).collect();
            return Some(Err(format!("M{d} is not in library/fasteners-metric.lua (it has {})", have.join(", "))));
        };
        let Some(pitch) = self.threads.iter().find(|t| (t.0 - d).abs() < 1e-9).map(|t| t.1) else {
            return Some(Err(format!("M{d} has no row in library/thread-metric.lua")));
        };
        // the name: the one given, else the size
        let rest = |from: usize, name: String| w.get(from..).filter(|r| !r.is_empty()).map_or(format!(" {name}"), |r| format!(" {}", r.join(" ")));
        let len = || w.get(2).and_then(|l| l.replace(',', ".").parse::<f64>().ok()).filter(|l| *l > 0.0).ok_or(format!("{kind} needs a length: {kind} M{d} 30"));
        // the numbers of a part this size may lack
        let need = |keys: &[&str], what: &str| -> Result<Vec<f64>, String> { keys.iter().map(|k| f.all.get(*k).copied().filter(|x| *x > 0.0).ok_or(format!("the library has no {what} M{d} ({k} is missing in library/fasteners-metric.lua)"))).collect() };
        Some(match kind {
            "bolt" => len().map(|len| format!("bolt {d} {pitch} {len} {} {} {}{}", f.across, f.head, f.hole, rest(3, format!("Bolt M{d}x{len}")))),
            "nut" => Ok(format!("nut {d} {pitch} {} {}{}", f.across, f.nut, rest(2, format!("Nut M{d}")))),
            "washer" if w.get(2) == Some(&"thick") => need(&["thick_washer_outside", "thick_washer_thickness"], "thick washer").map(|v| format!("washer {} {} {}{}", f.washer[0], v[0], v[1], rest(3, format!("Thick washer M{d}")))),
            "washer" => Ok(format!("washer {} {} {}{}", f.washer[0], f.washer[1], f.washer[2], rest(2, format!("Washer M{d}")))),
            "countersunk" => len().and_then(|len| need(&["countersunk_head", "countersunk_socket", "countersunk_socket_depth", "countersink"], "countersunk screw").map(|v| format!("countersunk {d} {pitch} {len} {} 90 {} {} {} {}{}", v[0], v[1], v[2], f.hole, v[3], rest(3, format!("Countersunk screw M{d}x{len}"))))),
            "capscrew" => len().and_then(|len| need(&["cap_head", "cap_head_height", "cap_socket", "cap_socket_depth", "counterbore", "counterbore_depth"], "cap screw").map(|v| format!("capscrew {d} {pitch} {len} {} {} {} {} {} {} {}{}", v[0], v[1], v[2], v[3], f.hole, v[4], v[5], rest(3, format!("Cap screw M{d}x{len}"))))),
            _ if w.get(3) == Some(&"pt") => len().and_then(|len| need(&["stud_pt_flange", "stud_pt_flange_height"], "weld stud of type PT").map(|v| format!("stud {d} {pitch} {len} {} {} {}{}", v[0], v[1], v[1], rest(4, format!("Weld stud PT M{d}x{len}"))))),
            _ => len().and_then(|len| need(&["stud_collar", "stud_collar_height", "stud_thread_from"], "weld stud of type PD").map(|v| format!("stud {d} {pitch} {len} {} {} {}{}", v[0], v[1], v[2], rest(3, format!("Weld stud M{d}x{len}"))))),
        })
    }

    fn read(text: &str) -> Library {
        let mut lib = Library { material: String::from("Sheet"), sheet: vec![], threads: read_threads(THREAD_FILE).unwrap_or_default(), fasteners: read_fasteners(FASTENER_FILE).unwrap_or_default(), problem: None };
        let root = match crate::luaml::read(text) {
            Ok(root) => root,
            Err(e) => {
                lib.problem = Some(format!("sheet library: {e}"));
                return lib;
            }
        };
        if let Some(m) = root.text("material") {
            lib.material = m.to_string();
        }
        let Some(sheets) = root.table("sheets") else {
            lib.problem = Some(String::from("sheet library: the table sheets = { ... } is missing"));
            return lib;
        };
        for (n, v) in sheets.list.iter().enumerate() {
            let crate::luaml::Value::Table(row) = v else {
                lib.problem = Some(format!("sheet library: row {} of sheets is not a table {{ ... }}", n + 1));
                continue;
            };
            let Some(t) = row.num("thickness").filter(|t| t.is_finite() && *t > 0.0) else {
                lib.problem = Some(format!("sheet library: row {} of sheets has no thickness above 0", n + 1));
                continue;
            };
            // without a radius the bend is as tight as the sheet is thick
            let r = row.num("inside_radius").filter(|r| r.is_finite() && *r > 0.0).unwrap_or(t);
            let k = row.num("k_factor").filter(|k| *k > 0.0 && *k <= 1.0);
            if row.get("k_factor").is_some() && k.is_none() && row.text("k_factor") != Some("auto") {
                lib.problem = Some(format!("sheet library: row {} of sheets: k_factor must be \"auto\" or a number up to 1", n + 1));
            }
            lib.sheet.push(SheetRow { t, r, k });
        }
        lib.sheet.sort_by(|a, b| a.t.total_cmp(&b.t));
        lib
    }

    pub fn defaults() -> Library {
        Library::read(SHEET_FILE)
    }

    /// reads library/<file> next to the program; writes it when it is not there
    pub fn load(dir: &std::path::Path, file: &str) -> Library {
        let mut lib = Library::load_sheet(dir, file);
        let path = dir.join("library").join("thread-metric.lua");
        match std::fs::read_to_string(&path) {
            Ok(text) => match read_threads(&text) {
                Ok(rows) if !rows.is_empty() => lib.threads = rows,
                Ok(_) => lib.problem = Some(String::from("thread-metric.lua has no rows: the built-in list is used")),
                Err(e) => lib.problem = Some(format!("thread-metric.lua: {e}")),
            },
            Err(_) => {
                let _ = std::fs::write(&path, THREAD_FILE);
            }
        }
        let path = dir.join("library").join("fasteners-metric.lua");
        match std::fs::read_to_string(&path) {
            Ok(text) => match read_fasteners(&text) {
                Ok(rows) if !rows.is_empty() => lib.fasteners = rows,
                Ok(_) => lib.problem = Some(String::from("fasteners-metric.lua has no rows: the built-in list is used")),
                Err(e) => lib.problem = Some(format!("fasteners-metric.lua: {e}")),
            },
            Err(_) => {
                let _ = std::fs::write(&path, FASTENER_FILE);
            }
        }
        lib
    }

    fn load_sheet(dir: &std::path::Path, file: &str) -> Library {
        let folder = dir.join("library");
        let path = folder.join(file);
        match std::fs::read_to_string(&path) {
            Ok(text) => {
                let lib = Library::read(&text);
                if lib.sheet.is_empty() {
                    let mut d = Library::defaults();
                    d.problem = Some(format!("{} has no rows: the built-in sheet list is used", path.display()));
                    return d;
                }
                lib
            }
            Err(_) => {
                let mut lib = Library::defaults();
                if let Err(e) = std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(&path, SHEET_FILE)) {
                    lib.problem = Some(format!("library not written: {e}"));
                }
                lib
            }
        }
    }

    /// the row of a thickness: the one of the library, or for a thickness that is not in
    /// it: radius = thickness, K from the rule
    pub fn row(&self, t: f64) -> SheetRow {
        self.sheet.iter().copied().find(|r| (r.t - t).abs() < 1e-9).unwrap_or(SheetRow { t, r: t, k: None })
    }

    /// the next thickness of the library above (step 1) or below (step -1) this one
    pub fn step(&self, t: f64, step: isize) -> f64 {
        let all = self.sheet.iter().map(|r| r.t);
        match step > 0 {
            true => all.clone().find(|x| *x > t + 1e-9),
            false => all.rev().find(|x| *x < t - 1e-9),
        }
        .unwrap_or(t)
    }
}
