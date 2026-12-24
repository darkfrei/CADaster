// the tables of the program: LuaML files (luaml.rs). The materials lie in the folder "library"
// next to the program; the tables of an add-on (sheet thicknesses, sizes of standard parts) lie
// in the folder of the add-on, addons\<name> (library_edit.rs `Kind` knows them all).
// A file that is missing is written with its built-in rows; change it with any editor.
use crate::library_edit::Kind;

/// one row of a size table of an add-on: its numbers by their names in the file
#[derive(Clone, Debug, Default)]
pub(crate) struct SizeRow {
    pub nums: std::collections::HashMap<String, f64>,
    /// its texts (a row of a file of executions: strength, material, coating)
    pub texts: std::collections::HashMap<String, String>,
    /// switched off in the file (off = true)
    pub off: bool,
}

impl SizeRow {
    /// a number of the row; 0 when the row does not have it
    pub fn n(&self, name: &str) -> f64 {
        self.nums.get(name).copied().unwrap_or(0.0)
    }
}

/// the rows of a size table, and what was wrong with rows that are left out: every required
/// number must be there and above 0. The order is that of the file, or by the first field
/// when the table says so (`sorted`)
pub(crate) fn read_sizes(kind: Kind, text: &str) -> Result<(Vec<SizeRow>, Option<String>), String> {
    let root = crate::luaml::read(text)?;
    let rows = root.table(kind.table()).ok_or(format!("the table {} = {{ ... }} is missing", kind.table()))?;
    let (mut out, mut trouble) = (vec![], None);
    for (n, v) in rows.list.iter().enumerate() {
        let crate::luaml::Value::Table(row) = v else { continue };
        let bad = kind.fields().iter().find(|f| f.required && !row.num(f.name).is_some_and(|x| x.is_finite() && x > 0.0));
        if let Some(f) = bad {
            trouble = Some(format!("row {}: {} is missing or not above 0 (the row is left out)", n + 1, f.name));
            continue;
        }
        let nums = row.named.iter().filter_map(|(k, v)| if let crate::luaml::Value::Num(x) = v { Some((k.clone(), *x)) } else { None }).collect();
        out.push(SizeRow { nums, texts: Default::default(), off: is_off(row) });
    }
    if let (true, Some(f)) = (kind.0.sorted, kind.fields().first()) {
        out.sort_by(|a: &SizeRow, b: &SizeRow| a.n(f.name).total_cmp(&b.n(f.name)));
    }
    Ok((out, trouble))
}

/// the rows of a file whose fields are texts and numbers (executions), in the order of the file
pub(crate) fn read_words(kind: Kind, text: &str) -> Result<(Vec<SizeRow>, Option<String>), String> {
    use crate::luaml::Value;
    let root = crate::luaml::read(text)?;
    let rows = root.table(kind.table()).ok_or(format!("the table {} = {{ ... }} is missing", kind.table()))?;
    let (mut out, mut trouble) = (vec![], None);
    for (n, v) in rows.list.iter().enumerate() {
        let Value::Table(row) = v else { continue };
        let good = |f: &crate::library_edit::Field| match f.kind {
            crate::library_edit::FieldKind::Text => match row.get(f.name) {
                None => !f.required,
                // (a project line holds the text: plain letters, no quotes)
                Some(Value::Str(t)) => !(f.required && t.trim().is_empty()) && t.chars().all(|c| (' '..='~').contains(&c) && c != '"' && c != ';'),
                _ => false,
            },
            _ => row.num(f.name).map_or(!f.required, |x| x.is_finite() && x > 0.0),
        };
        if let Some(f) = kind.fields().iter().find(|f| !good(f)) {
            trouble = Some(format!("row {}: {} is missing or is not what it should be (the row is left out)", n + 1, f.name));
            continue;
        }
        let nums = row.named.iter().filter_map(|(k, v)| if let Value::Num(x) = v { Some((k.clone(), *x)) } else { None }).collect();
        let texts = row.named.iter().filter_map(|(k, v)| if let Value::Str(x) = v { Some((k.clone(), x.trim().to_string())) } else { None }).collect();
        out.push(SizeRow { nums, texts, off: is_off(row) });
    }
    Ok((out, trouble))
}

/// the rows of a file of an add-on, sizes or executions
pub(crate) fn read_rows(kind: Kind, text: &str) -> Result<(Vec<SizeRow>, Option<String>), String> {
    match kind.fields().iter().any(|f| f.kind == crate::library_edit::FieldKind::Text) {
        true => read_words(kind, text),
        false => read_sizes(kind, text),
    }
}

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

/// a row with off = true is switched off in the settings window (a row without it is on)
pub(crate) fn is_off(row: &crate::luaml::Table) -> bool {
    matches!(row.get("off"), Some(crate::luaml::Value::Bool(true)))
}

/// one material of the library
#[derive(Clone, Debug)]
pub struct Material {
    pub name: String,
    /// g/cm3
    pub density: f64,
    /// MPa
    pub elasticity: f64,
    pub color: u32,
    pub thicknesses: Vec<f64>,
    /// switched off in the file (off = true): not offered in lists, but a part keeps it
    pub off: bool,
}

pub const MATERIAL_FILE: &str = "\
--[[
  CADaster library: materials.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per material:
    name          as it is shown in the lists and written into the project
    density       g/cm3: the mass of a part is its volume times this
    elasticity    Young's modulus in MPa (N/mm2); stored and shown, not used in
                  calculations yet. For rubbers it is only a rough number: they are not
                  linear.
    color         the standard color of parts of this material, \"#rrggbb\". A part may carry
                  a color of its own (command: color #rrggbb), which then wins.
    thicknesses   the sheet thicknesses in mm this material comes in (empty: not a sheet
                  material). The bend radius and K of a thickness come from
                  sheet-steel.lua when the material named there is this one; else the
                  inside radius is the thickness and K follows the rule of DIN 6935.
  The numbers are typical handbook values entered from memory, NOT checked against data
  sheets: take them as starting values and enter those of your supplier.
  Add, remove and reorder rows freely; the lists in the program show them in this order.
]]

materials = {
  { name = \"Steel S235\", density = 7.85, elasticity = 210000, color = \"#8f9aa6\", thicknesses = { 0.5, 0.8, 1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10, 12, 15, 20, 25, 30 } },
  { name = \"Steel S355\", density = 7.85, elasticity = 210000, color = \"#87929e\", thicknesses = { 2, 3, 4, 5, 6, 8, 10, 12, 15, 20, 25, 30 } },
  { name = \"Steel DC01\", density = 7.85, elasticity = 210000, color = \"#9aa5b0\", thicknesses = { 0.5, 0.8, 1, 1.2, 1.5, 2, 2.5, 3 } },
  { name = \"Steel galvanized DX51D\", density = 7.85, elasticity = 210000, color = \"#b4bcc4\", thicknesses = { 0.5, 0.8, 1, 1.2, 1.5, 2, 2.5, 3 } },
  { name = \"Spring steel C75S\", density = 7.85, elasticity = 210000, color = \"#70767e\", thicknesses = { 0.2, 0.3, 0.5, 0.8, 1, 1.5, 2 } },
  { name = \"Tool steel 1.2379\", density = 7.7, elasticity = 210000, color = \"#666c74\", thicknesses = {  } },
  { name = \"Stainless 1.4301 (304)\", density = 7.9, elasticity = 200000, color = \"#c3c8cd\", thicknesses = { 0.5, 0.8, 1, 1.2, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10 } },
  { name = \"Stainless 1.4404 (316L)\", density = 8.0, elasticity = 200000, color = \"#bfc5cb\", thicknesses = { 0.5, 0.8, 1, 1.5, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"Stainless 1.4016 (430)\", density = 7.7, elasticity = 220000, color = \"#c9cdd1\", thicknesses = { 0.5, 0.8, 1, 1.5, 2, 3 } },
  { name = \"Stainless 1.4571 (316Ti)\", density = 8.0, elasticity = 200000, color = \"#b9bfc5\", thicknesses = { 1, 1.5, 2, 3, 4, 5, 6 } },
  { name = \"Cast iron EN-GJL-250\", density = 7.2, elasticity = 110000, color = \"#5c6066\", thicknesses = {  } },
  { name = \"Aluminium EN AW-5754\", density = 2.67, elasticity = 70000, color = \"#d0d4d8\", thicknesses = { 0.5, 0.8, 1, 1.5, 2, 2.5, 3, 4, 5, 6, 8, 10 } },
  { name = \"Aluminium EN AW-6082\", density = 2.7, elasticity = 70000, color = \"#cdd1d6\", thicknesses = { 1, 1.5, 2, 3, 4, 5, 6, 8, 10, 12, 15, 20 } },
  { name = \"Aluminium EN AW-6060\", density = 2.7, elasticity = 69500, color = \"#d4d8dc\", thicknesses = {  } },
  { name = \"Aluminium EN AW-7075\", density = 2.81, elasticity = 72000, color = \"#c4c9ce\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"Aluminium EN AW-1050\", density = 2.71, elasticity = 69000, color = \"#dadde0\", thicknesses = { 0.5, 0.8, 1, 1.5, 2, 3 } },
  { name = \"Copper Cu-ETP\", density = 8.93, elasticity = 127000, color = \"#c8794a\", thicknesses = { 0.5, 1, 1.5, 2, 3, 4, 5 } },
  { name = \"Brass CuZn37\", density = 8.44, elasticity = 110000, color = \"#cfae5a\", thicknesses = { 0.5, 1, 1.5, 2, 3, 4, 5 } },
  { name = \"Bronze CuSn8\", density = 8.8, elasticity = 115000, color = \"#b0803f\", thicknesses = { 0.5, 1, 2, 3 } },
  { name = \"Titanium Grade 2\", density = 4.51, elasticity = 105000, color = \"#a9aeb4\", thicknesses = { 0.5, 1, 1.5, 2, 3, 4, 5 } },
  { name = \"Titanium Ti6Al4V\", density = 4.43, elasticity = 114000, color = \"#9da2a8\", thicknesses = { 1, 2, 3, 4, 5 } },
  { name = \"PLA (printed)\", density = 1.24, elasticity = 3500, color = \"#e8e8e0\", thicknesses = {  } },
  { name = \"PETG (printed)\", density = 1.27, elasticity = 2100, color = \"#dfe6ec\", thicknesses = {  } },
  { name = \"ABS\", density = 1.05, elasticity = 2300, color = \"#e2dccb\", thicknesses = {  } },
  { name = \"ASA\", density = 1.07, elasticity = 2200, color = \"#d8d2c2\", thicknesses = {  } },
  { name = \"PA6 (nylon)\", density = 1.14, elasticity = 3000, color = \"#e9e4d4\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"PA12\", density = 1.02, elasticity = 1700, color = \"#ebe7da\", thicknesses = {  } },
  { name = \"POM-C\", density = 1.41, elasticity = 2800, color = \"#f0efe9\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 20 } },
  { name = \"PC (polycarbonate)\", density = 1.2, elasticity = 2350, color = \"#dfe9ee\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"PMMA (acrylic)\", density = 1.19, elasticity = 3200, color = \"#e6f0f2\", thicknesses = { 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"PE-HD\", density = 0.95, elasticity = 1000, color = \"#eef0ee\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10, 12, 15, 20 } },
  { name = \"PP\", density = 0.91, elasticity = 1400, color = \"#e9ebe6\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"PTFE\", density = 2.16, elasticity = 500, color = \"#f3f3f0\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"PVC-U\", density = 1.4, elasticity = 3000, color = \"#a9adb0\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"TPU 95A (printed)\", density = 1.21, elasticity = 26, color = \"#4a4d52\", thicknesses = {  } },
  { name = \"Rubber NBR 70\", density = 1.25, elasticity = 7, color = \"#2e3033\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"Rubber EPDM 70\", density = 1.2, elasticity = 6, color = \"#35373a\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"Rubber FKM 75\", density = 1.85, elasticity = 8, color = \"#3b3a36\", thicknesses = { 1, 2, 3, 4, 5 } },
  { name = \"Rubber NR 45\", density = 1.05, elasticity = 2, color = \"#6a5a48\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"Silicone VMQ 60\", density = 1.15, elasticity = 4, color = \"#b8443c\", thicknesses = { 0.5, 1, 2, 3, 4, 5, 6 } },
  { name = \"Polyurethane PUR 90\", density = 1.2, elasticity = 40, color = \"#c9a13a\", thicknesses = { 1, 2, 3, 4, 5, 6, 8, 10 } },
  { name = \"Plywood birch\", density = 0.68, elasticity = 12000, color = \"#d6b98a\", thicknesses = { 3, 4, 6, 9, 12, 15, 18, 21 } },
  { name = \"MDF\", density = 0.75, elasticity = 3000, color = \"#b99b72\", thicknesses = { 3, 6, 10, 12, 16, 19, 22 } },
}
";

pub(crate) fn read_materials(text: &str) -> Result<Vec<Material>, String> {
    let root = crate::luaml::read(text)?;
    let rows = root.table("materials").ok_or("the table materials = { ... } is missing")?;
    let mut out = vec![];
    for (n, v) in rows.list.iter().enumerate() {
        let crate::luaml::Value::Table(row) = v else { continue };
        let name = row.text("name").filter(|s| !s.trim().is_empty()).ok_or(format!("row {}: name is missing", n + 1))?.trim().to_string();
        let color = row.text("color").and_then(|c| u32::from_str_radix(c.trim_start_matches('#'), 16).ok()).unwrap_or(0xa0a8b0);
        let mut thicknesses: Vec<f64> = row.table("thicknesses").map_or(vec![], |t| t.list.iter().filter_map(|v| match v {
            crate::luaml::Value::Num(x) if *x > 0.0 => Some(*x),
            _ => None,
        }).collect());
        thicknesses.sort_by(f64::total_cmp);
        out.push(Material { name, density: row.num("density").filter(|d| *d > 0.0).unwrap_or(1.0), elasticity: row.num("elasticity").filter(|e| *e > 0.0).unwrap_or(0.0), color, thicknesses, off: is_off(row) });
    }
    Ok(out)
}

#[derive(Clone)]
pub struct Library {
    pub material: String,
    pub sheet: Vec<SheetRow>,
    /// all materials, in the order of the file
    pub materials: Vec<Material>,
    /// the size tables of the add-ons (bolts, threads, pins ...) and their rows. A table is known
    /// by its add-on AND its file: two libraries may both call theirs sizes.lua
    pub(crate) sizes: Vec<(Kind, Vec<SizeRow>)>,
    /// the rows that are switched off in the files (off = true). The lists above hold only
    /// the rows that are on; these are kept so that a part which uses one still finds it
    pub materials_off: Vec<Material>,
    pub sheet_off: Vec<SheetRow>,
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

impl Library {
    // the rows that are on go into the lists, the rows that are off are kept apart
    fn take_materials(&mut self, rows: Vec<Material>) {
        (self.materials_off, self.materials) = rows.into_iter().partition(|m| m.off);
    }

    // the materials from a text; when it cannot be read the built-in list stays
    fn take_material_text(&mut self, text: &str) {
        match read_materials(text) {
            Ok(rows) if !rows.is_empty() => self.take_materials(rows),
            Ok(_) => self.problem = Some(String::from("materials.lua has no rows: the built-in list is used")),
            Err(e) => self.problem = Some(format!("materials.lua: {e}")),
        }
    }

    // a size table of an add-on from a text; when it cannot be read the built-in rows stay
    pub(crate) fn take_sizes(&mut self, kind: Kind, text: &str) {
        let file = kind.0.file;
        match read_rows(kind, text) {
            Ok((rows, trouble)) if !rows.is_empty() => {
                self.sizes.retain(|s| s.0 != kind);
                self.sizes.push((kind, rows));
                if let Some(t) = trouble {
                    self.problem = Some(format!("{file}: {t}"));
                }
            }
            Ok((_, trouble)) => self.problem = Some(format!("{file} has no rows{}: the built-in list is used", trouble.map(|t| format!(" ({t})")).unwrap_or_default())),
            Err(e) => self.problem = Some(format!("{file}: {e}")),
        }
    }

    /// the library from texts instead of the files: the same readers, the same messages. The
    /// settings window uses it in a run without files.
    pub fn from_texts(text_of: &dyn Fn(Kind) -> String) -> Library {
        let mut lib = Library::read(&text_of(Kind::Sheet));
        if lib.sheet.is_empty() && lib.sheet_off.is_empty() {
            lib = Library::defaults();
            lib.problem = Some(String::from("the sheet list has no rows: the built-in sheet list is used"));
        }
        lib.take_material_text(&text_of(Kind::Materials));
        for k in crate::addons::size_files() {
            lib.take_sizes(k, &text_of(k));
        }
        lib
    }

    /// every row of a size table (switched off ones too), in the order of the table
    pub(crate) fn sizes(&self, kind: Kind) -> &[SizeRow] {
        self.sizes.iter().find(|s| s.0 == kind).map_or(&[], |s| &s.1)
    }

    /// the rows of a size table that are on: the ones that are offered
    pub(crate) fn sizes_on(&self, kind: Kind) -> Vec<&SizeRow> {
        self.sizes(kind).iter().filter(|r| !r.off).collect()
    }

    pub(crate) fn read(text: &str) -> Library {
        let sizes = crate::addons::size_files().into_iter().map(|k| (k, read_rows(k, k.builtin()).map(|r| r.0).unwrap_or_default())).collect();
        let mut lib = Library { material: String::from("Sheet"), sheet: vec![], sizes, materials: read_materials(MATERIAL_FILE).unwrap_or_default(), materials_off: vec![], sheet_off: vec![], problem: None };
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
            match is_off(row) {
                true => lib.sheet_off.push(SheetRow { t, r, k }),
                false => lib.sheet.push(SheetRow { t, r, k }),
            }
        }
        lib.sheet.sort_by(|a, b| a.t.total_cmp(&b.t));
        lib.sheet_off.sort_by(|a, b| a.t.total_cmp(&b.t));
        lib
    }

    pub fn defaults() -> Library {
        Library::read(SHEET_FILE)
    }

    /// reads the library files beside the program. A file that is not there is written, but
    /// not one of an add-on that is off: that add-on writes nothing (its rows are the built-in
    /// ones, so that a project which holds its commands still replays)
    pub fn load(dir: &std::path::Path, set: &crate::settings::Settings) -> Library {
        let write = |k: Kind| k.0.owner.is_none_or(|a| crate::addons::on_in(set, a));
        let path = |k: Kind| crate::places::table_file(dir, k.0.owner, &k.file(set));
        let mut lib = Library::load_sheet(&path(Kind::Sheet), write(Kind::Sheet));
        let mut others = vec![Kind::Materials];
        others.extend(crate::addons::size_files());
        for k in others {
            let path = path(k);
            match std::fs::read_to_string(&path) {
                Ok(text) if k == Kind::Materials => lib.take_material_text(&text),
                Ok(text) => lib.take_sizes(k, &text),
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => lib.problem = Some(format!("{} cannot be read: {e}; the built-in list is used", path.display())),
                Err(_) if write(k) => {
                    if let Some(d) = path.parent() {
                        let _ = std::fs::create_dir_all(d);
                    }
                    let _ = crate::keeping::write(&path, k.builtin());
                }
                Err(_) => {}
            }
        }
        lib
    }

    fn load_sheet(path: &std::path::Path, write: bool) -> Library {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                let lib = Library::read(&text);
                if lib.sheet.is_empty() && lib.sheet_off.is_empty() {
                    let mut d = Library::defaults();
                    d.problem = Some(format!("{} has no rows: the built-in sheet list is used", path.display()));
                    return d;
                }
                lib
            }
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                let mut lib = Library::defaults();
                lib.problem = Some(format!("{} cannot be read: {e}; the built-in sheet list is used", path.display()));
                lib
            }
            Err(_) => {
                let mut lib = Library::defaults();
                if write {
                    let made = path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| crate::keeping::write(path, SHEET_FILE));
                    if let Err(e) = made {
                        lib.problem = Some(format!("library not written: {e}"));
                    }
                }
                lib
            }
        }
    }

    /// the row of a thickness: the one of the library, or for a thickness that is not in
    /// it: radius = thickness, K from the rule
    pub fn row(&self, t: f64) -> SheetRow {
        self.sheet.iter().chain(self.sheet_off.iter()).copied().find(|r| (r.t - t).abs() < 1e-9).unwrap_or(SheetRow { t, r: t, k: None })
    }

    pub fn material(&self, name: &str) -> Option<&Material> {
        self.materials.iter().chain(self.materials_off.iter()).find(|m| m.name == name)
    }

    /// the bending numbers of a thickness of a material: the detailed rows of the sheet
    /// file belong to the material named in it; every other material bends with the
    /// inside radius of its thickness and the K of the rule
    pub fn row_of(&self, material: &str, t: f64) -> SheetRow {
        if material == self.material { self.row(t) } else { SheetRow { t, r: t, k: None } }
    }

    /// the thicknesses a material comes in
    pub fn thicknesses(&self, material: &str) -> Vec<f64> {
        match self.material(material) {
            Some(m) if !m.thicknesses.is_empty() => m.thicknesses.iter().copied().filter(|t| material != self.material || !self.sheet_off.iter().any(|r| (r.t - t).abs() < 1e-9)).collect(),
            _ if material == self.material => self.sheet.iter().map(|r| r.t).collect(),
            _ => vec![],
        }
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
