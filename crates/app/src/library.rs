// the libraries of the program: text files in the folder "library" next to the program.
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
    pub problem: Option<String>,
}

/// the K of a bend when the library gives none: the rule of DIN 6935,
/// k = 0.65 + 0.5 lg(r / s), at most 1, and K = k / 2 (the DIN k counts in half thicknesses)
pub fn k_of(r: f64, t: f64) -> f64 {
    ((0.65 + 0.5 * (r / t).max(1e-9).log10()).clamp(0.0, 1.0)) / 2.0
}

pub const SHEET_FILE: &str = "\
# CADaster library: sheet material. One row per thickness, numbers in mm.
#
#   thickness  inside_radius  k_factor  v_die  smallest_flange  checked
#
# inside_radius    the radius a bend gets on its inside
# k_factor         where the fibre lies that keeps its length in a bend, counted from the
#                  inside, as a part of the thickness (0.5 = the middle). This is the K of
#                  SolidWorks, FreeCAD, Fusion. The k of DIN 6935 is twice this number.
#                  auto = from the rule of DIN 6935:  K = (0.65 + 0.5 lg(radius/thickness)) / 2
# v_die            the usual width of the die for air bending (not used yet, for warnings)
# smallest_flange  the shortest leg that can be bent, about 0.7 x v_die (not used yet)
# checked          yes = you have entered the numbers of your own shop
#                  no  = starting values from general tables: the radius is 1 x thickness
#                        up to 6 mm, and for 8 mm and more 2 x thickness is only a guess
#                        (no data found). See docs/research-sheet-bending.md.
#
# The flat length of a bent part is: all straight parts + for every bend
#   angle x (inside_radius + k_factor x thickness)
#
material = Steel S235
1     1    auto   8    6   no
2     2    auto  12    9   no
3     3    auto  16   12   no
4     4    auto  24   17   no
5     5    auto  30   21   no
6     6    auto  40   28   no
8    16    auto  60   42   no
10   20    auto  60   42   no
12   24    auto  80   56   no
15   30    auto   -    -   no
20   40    auto   -    -   no
25   50    auto   -    -   no
30   60    auto   -    -   no
# more rows are fine, for example:
# 1.5  1.5  auto  12   9   no
# 2.5  2.5  auto  12   9   no
";

impl Library {
    fn read(text: &str) -> Library {
        let mut lib = Library { material: String::from("Sheet"), sheet: vec![], problem: None };
        for (n, line) in text.lines().enumerate() {
            let line = line.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                if key.trim() == "material" {
                    lib.material = value.trim().to_string();
                    continue;
                }
            }
            let w: Vec<&str> = line.split_whitespace().collect();
            let num = |i: usize| w.get(i).and_then(|s| s.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0);
            match (num(0), num(1)) {
                (Some(t), Some(r)) => {
                    let k = num(2).filter(|k| *k <= 1.0);
                    if w.get(2).is_some_and(|s| *s != "auto") && k.is_none() {
                        lib.problem = Some(format!("sheet library line {}: the k_factor must be auto or a number up to 1", n + 1));
                    }
                    lib.sheet.push(SheetRow { t, r, k });
                }
                _ => lib.problem = Some(format!("sheet library line {}: not understood: {line}", n + 1)),
            }
        }
        lib.sheet.sort_by(|a, b| a.t.total_cmp(&b.t));
        lib
    }

    pub fn defaults() -> Library {
        Library::read(SHEET_FILE)
    }

    /// reads library/<file> next to the program; writes it when it is not there
    pub fn load(dir: &std::path::Path, file: &str) -> Library {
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
