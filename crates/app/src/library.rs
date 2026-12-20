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

pub struct Library {
    pub material: String,
    pub sheet: Vec<SheetRow>,
    /// metric threads: nominal diameter and pitch of the coarse series
    pub threads: Vec<(f64, f64)>,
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

    fn read(text: &str) -> Library {
        let mut lib = Library { material: String::from("Sheet"), sheet: vec![], threads: read_threads(THREAD_FILE).unwrap_or_default(), problem: None };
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
