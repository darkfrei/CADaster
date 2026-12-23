// the TREE of the profiles: type -> norm (or the series of a maker) -> size, with the rules that
// draw a section from the numbers of a row. Everything is data (LuaML): the built-in library lies
// in data\ here and is part of the program; a maker or the person adds folders of their own,
// addons\profiles-<name>\ in the folder of the program (examples\profiles-sample is the sample to
// copy). The files are read once, at the first use.
//
// A folder with an error is left out whole. Two folders that define the same type, shape or norm:
// neither of the two is used; what is built in always stays.
use crate::addons::data::{leak, rows, text, texts, word, Expr, Template};
use crate::doc::short;
use crate::luaml::{self, Table, Value};
use std::path::Path;
use std::sync::LazyLock;

/// the first part of the name of a folder that joins this tree
pub(crate) const FOLDER: &str = "profiles-";

pub(crate) struct Type {
    pub word: String,
    pub title: String,
    folder: String,
}

/// how a section is drawn from the numbers of a row
struct Shape {
    word: String,
    folder: String,
    columns: Vec<&'static str>,
    values: Vec<(&'static str, Expr)>,
    checks: Vec<(Expr, Template)>,
    lines: Vec<Template>,
}

/// a material profiles are made of: its short name, and its name in the library of materials
pub(crate) struct Mat {
    pub name: String,
    pub material: String,
    also: Vec<String>,
}

pub(crate) struct Size {
    pub name: String,
    pub nums: Vec<(&'static str, f64)>,
    /// cm2 and kg/m as the source prints them: they check the row, nothing is built from them
    pub area: Option<f64>,
    pub mass: Option<f64>,
    pub article: Option<String>,
    /// how many independent sources agree on the row (1 or 2); shown nowhere yet
    #[cfg_attr(not(test), allow(dead_code))]
    pub sources: Option<f64>,
    /// a fixed section: its own outline and openings
    fixed: Vec<String>,
}

pub(crate) struct Norm {
    pub typ: String,
    pub name: String,
    pub title: String,
    pub by: String,
    pub series: bool,
    pub folder: String,
    /// the word of the shape; None: every size brings its own outline
    shape: Option<String>,
    pub base: String,
    pub materials: Vec<String>,
    /// kg/m3, only when the masses of the table were computed with another one than that of base
    #[cfg_attr(not(test), allow(dead_code))]
    pub density: Option<f64>,
    /// off until the person switches it on
    pub on: bool,
    pub sizes: Vec<Size>,
}

impl Norm {
    pub fn path(&self) -> String {
        format!("{}/{}", self.typ, self.name)
    }
    pub fn columns(&self) -> Vec<&'static str> {
        self.sizes.first().map_or(vec![], |s| s.nums.iter().map(|n| n.0).collect())
    }
}

#[derive(Default)]
pub(crate) struct Tree {
    pub types: Vec<Type>,
    pub mats: Vec<Mat>,
    pub norms: Vec<Norm>,
    shapes: Vec<Shape>,
    /// what was wrong with the folders
    pub problems: Vec<String>,
}

macro_rules! built_in {
    ($($f:literal),* $(,)?) => { &[$(($f, include_str!(concat!("data/", $f)))),*] };
}

const BUILT_IN: &[(&str, &str)] = built_in![
    "library.lua", "materials.lua", "en10365-ipe.lua", "en10365-hea.lua", "en10365-heb.lua", "en10365-hem.lua", "en10365-upe.lua", "din1026-1-upn.lua",
    "en10056-1-equal.lua", "en10056-1-unequal.lua", "en10055-t.lua", "en10210-2-shs.lua", "en10219-2-shs.lua", "en10210-2-rhs.lua", "en10219-2-rhs.lua",
    "en10210-2-chs.lua", "en10219-2-chs.lua", "iso1127.lua", "en10058-flat.lua", "en10059-square.lua", "en10060-round.lua",
];

static TREE: LazyLock<Tree> = LazyLock::new(|| {
    let mut t = Tree::built_in();
    if let Some(base) = crate::addons::data::base() {
        t.add_folders(&base.join("addons"));
        t.problems.iter().for_each(|p| crate::addons::data::problem(p.clone()));
    }
    t
});

#[cfg(test)]
thread_local! {
    /// a tree only this test has
    pub(crate) static OTHER: std::cell::Cell<Option<&'static Tree>> = const { std::cell::Cell::new(None) };
}

/// the profiles the program knows
pub(crate) fn tree() -> &'static Tree {
    #[cfg(test)]
    if let Some(t) = OTHER.get() {
        return t;
    }
    &TREE
}

/// two names are the same: letters without case, blanks do not count (ipe200 = IPE 200)
pub(crate) fn same(a: &str, b: &str) -> bool {
    let bare = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
    bare(a) == bare(b)
}

// a part of a path of the settings: it holds none of the signs that divide paths
fn part(t: &Table, key: &str) -> Result<String, String> {
    let s = text(t, key)?;
    match s.trim() == s && !s.is_empty() && !s.contains(['/', '@', '*', '"', ';']) {
        true => Ok(s),
        false => Err(format!("{key} = \"{s}\": a name has no / @ * ; or quote in it")),
    }
}

fn some(t: &Table, key: &str) -> Result<Option<String>, String> {
    if t.get(key).is_some() { text(t, key).map(Some) } else { Ok(None) }
}

impl Shape {
    fn read(name: &str, t: &Table, folder: &str) -> Result<Shape, String> {
        let columns: Vec<&'static str> = texts(t, "columns")?.into_iter().map(|c| word(c).map(leak)).collect::<Result<_, _>>()?;
        let mut names = columns.clone();
        let mut values = vec![];
        if t.get("values").is_some() {
            for r in rows(t, "values")? {
                let [Value::Str(n), Value::Str(e)] = &r.list[..] else { return Err(String::from("values: each is { \"name\", \"formula\" }")) };
                let e = Expr::read(e, &names)?;
                let n = leak(word(n.clone())?);
                names.push(n);
                values.push((n, e));
            }
        }
        let mut checks = vec![];
        if t.get("checks").is_some() {
            for c in rows(t, "checks")? {
                checks.push((Expr::read(&text(c, "above_zero")?, &names)?, Template::read(&text(c, "say")?, &names)?));
            }
        }
        let lines = texts(t, "lines")?.iter().map(|l| Template::read(drawing(l)?, &names)).collect::<Result<_, _>>()?;
        Ok(Shape { word: name.to_string(), folder: folder.to_string(), columns, values, checks, lines })
    }

    fn draw(&self, nums: &[(&'static str, f64)]) -> Result<Vec<String>, String> {
        let mut all = nums.to_vec();
        for (n, e) in &self.values {
            let x = e.value(&|k| all.iter().find(|v| v.0 == k).map_or(0.0, |v| v.1));
            all.push((n, x));
        }
        let get = |k: &str| all.iter().find(|v| v.0 == k).map_or(0.0, |v| v.1);
        for (e, say) in &self.checks {
            let x = e.value(&get);
            if !(x.is_finite() && x > 0.0) {
                return Err(say.fill(&get, &short));
            }
        }
        Ok(self.lines.iter().map(|l| l.fill(&get, &|x| format!("{x}"))).collect())
    }
}

// the only commands a section may hold: a folder of somebody else can draw and nothing more
fn drawing(line: &str) -> Result<&str, String> {
    match matches!(line.split_whitespace().next(), Some("poly" | "rect" | "circle")) && !line.contains([';', '"', '\n']) {
        true => Ok(line),
        false => Err(format!("lines: \"{}\": only poly, rect and circle are possible", line.chars().take(30).collect::<String>())),
    }
}

impl Size {
    fn read(r: &Table, columns: Option<&[&'static str]>) -> Result<Size, String> {
        let name = part(r, "size")?;
        let at = |e: String| format!("{name}: {e}");
        let num = |k: &str| r.num(k).filter(|x| x.is_finite() && *x > 0.0);
        let nums = match columns {
            Some(c) => c.iter().map(|k| num(k).map(|x| (*k, x)).ok_or(at(format!("{k} is missing or not above 0")))).collect::<Result<_, _>>()?,
            None => ["h", "b"].into_iter().filter_map(|k| num(k).map(|x| (k, x))).collect(),
        };
        let mut fixed = vec![];
        if columns.is_none() {
            // `points ...` are the words that follow poly
            let line = |s: String| if s.starts_with("points") { format!("poly {s}") } else { s };
            fixed.push(line(text(r, "outline").map_err(at)?));
            if r.get("holes").is_some() {
                fixed.extend(texts(r, "holes").map_err(at)?.into_iter().map(line));
            }
            for l in &fixed {
                drawing(l).map_err(at)?;
            }
        }
        Ok(Size { nums, area: num("area"), mass: num("mass"), article: some(r, "article").map_err(at)?, sources: r.num("sources"), fixed, name })
    }
}

impl Tree {
    /// the library that is part of the program
    pub(crate) fn built_in() -> Tree {
        let mut t = Tree::default();
        let file = |f: &str| BUILT_IN.iter().find(|b| b.0 == f).map(|b| b.1.to_string());
        match Tree::folder("profiles", &file).and_then(|f| Ok((f, Tree::materials(&file("materials.lua").unwrap_or_default())?))) {
            Ok((f, mats)) => {
                t = f;
                t.mats = mats;
                t.settle();
            }
            Err(e) => t.problems.push(format!("the built-in library profiles: {e}")),
        }
        t
    }

    fn materials(s: &str) -> Result<Vec<Mat>, String> {
        let root = luaml::read(s)?;
        rows(&root, "materials")?.into_iter().map(|m| Ok(Mat { name: part(m, "name")?, material: text(m, "material")?, also: if m.get("also").is_some() { texts(m, "also")? } else { vec![] } })).collect()
    }

    // one folder: its types, shapes and norms
    fn folder(name: &str, file: &dyn Fn(&str) -> Option<String>) -> Result<Tree, String> {
        let root = luaml::read(&file("library.lua").ok_or("library.lua is not there")?).map_err(|e| format!("library.lua: {e}"))?;
        if text(&root, "name")? != name {
            return Err(String::from("name is not the name of the folder"));
        }
        if name != "profiles" && root.text("adds_to") != Some("profiles") {
            return Err(String::from("adds_to = \"profiles\" is missing"));
        }
        let mut t = Tree::default();
        let own = name.to_string();
        if root.get("types").is_some() {
            for r in rows(&root, "types")? {
                t.types.push(Type { word: word(text(r, "word")?)?, title: text(r, "title")?, folder: own.clone() });
            }
        }
        for (n, v) in root.table("shapes").map_or(&[][..], |s| &s.named[..]) {
            let Value::Table(s) = v else { return Err(format!("shapes: {n} is not a table")) };
            t.shapes.push(Shape::read(n, s, name).map_err(|e| format!("shape {n}: {e}"))?);
        }
        let by = some(&root, "by")?;
        for r in rows(&root, "norms")? {
            let n = part(r, "name")?;
            let at = |e: String| format!("{n}: {e}");
            let shape = Some(text(r, "shape").map_err(at)?).filter(|s| s != "fixed");
            let f = text(r, "file").map_err(at)?;
            if !f.ends_with(".lua") || f.contains(['/', '\\', ':']) {
                return Err(at(format!("file: \"{f}\" is not the name of a table in this folder")));
            }
            let table = luaml::read(&file(&f).ok_or(at(format!("its table {f} is not there")))?).map_err(|e| format!("{f}: {e}"))?;
            // the columns are those of the shape: of this folder, else of the built-in library
            let columns = match &shape {
                None => None,
                Some(s) => {
                    let of = |t: &Tree| t.shapes.iter().find(|x| x.word == *s).map(|x| x.columns.clone());
                    Some(of(&t).or_else(|| if name == "profiles" { None } else { of(&TREE_BUILT_IN) }).ok_or(at(format!("there is no shape {s}")))?)
                }
            };
            let sizes: Vec<Size> = rows(&table, "sizes")?.into_iter().map(|r| Size::read(r, columns.as_deref())).collect::<Result<_, _>>().map_err(|e| format!("{f}: {e}"))?;
            for (i, s) in sizes.iter().enumerate() {
                if sizes[..i].iter().any(|x| same(&x.name, &s.name)) {
                    return Err(format!("{f}: {} is there twice", s.name));
                }
            }
            t.norms.push(Norm {
                typ: text(r, "type").map_err(at)?,
                title: text(r, "title").map_err(at)?,
                by: some(r, "by")?.or_else(|| by.clone()).unwrap_or_default(),
                series: matches!(r.get("series"), Some(Value::Bool(true))),
                folder: own.clone(),
                shape,
                base: text(r, "base").map_err(at)?,
                materials: if r.get("materials").is_some() { texts(r, "materials").map_err(at)? } else { vec![] },
                density: r.num("density"),
                on: !matches!(r.get("on"), Some(Value::Bool(false))),
                sizes,
                name: n,
            });
        }
        Ok(t)
    }

    /// the folders profiles-<name> in this folder join the tree
    pub(crate) fn add_folders(&mut self, addons: &Path) {
        let mut names: Vec<String> = std::fs::read_dir(addons).map_or(vec![], |d| d.flatten().filter_map(|e| e.file_name().into_string().ok()).collect());
        names.retain(|n| n.starts_with(FOLDER) && addons.join(n).is_dir());
        names.sort();
        let mut more = vec![];
        for n in names {
            match Tree::folder(&n, &|f| std::fs::read_to_string(addons.join(&n).join(f)).ok()) {
                Ok(t) => more.push(t),
                Err(e) => self.problems.push(format!("addons/{n}: {e} (this folder is left out)")),
            }
        }
        // the same thing twice: what is built in stays, of two folders neither is used
        let mut seen: Vec<(String, String)> = vec![];
        self.keys().into_iter().for_each(|k| seen.push(k));
        let mut gone: Vec<(String, String)> = vec![];
        for t in &more {
            for (what, folder) in t.keys() {
                match seen.iter().find(|s| s.0 == what) {
                    Some((_, other)) => {
                        let both = other != "profiles";
                        self.problems.push(format!("{what} is in addons/{other} and in addons/{folder}: {}, rename one", if both { "neither is used" } else { "the built-in one is used" }));
                        gone.push((what.clone(), folder));
                        if both {
                            gone.push((what, other.clone()));
                        }
                    }
                    None => seen.push((what, folder)),
                }
            }
        }
        let stays = |what: String, folder: &str| !gone.iter().any(|g| g.0 == what && g.1 == folder);
        for t in more {
            self.types.extend(t.types.into_iter().filter(|x| stays(format!("type {}", x.word), &x.folder)));
            self.shapes.extend(t.shapes.into_iter().filter(|x| stays(format!("shape {}", x.word), &x.folder)));
            self.norms.extend(t.norms.into_iter().filter(|x| stays(x.path(), &x.folder)));
        }
        self.settle();
    }

    fn keys(&self) -> Vec<(String, String)> {
        let types = self.types.iter().map(|x| (format!("type {}", x.word), x.folder.clone()));
        let shapes = self.shapes.iter().map(|x| (format!("shape {}", x.word), x.folder.clone()));
        types.chain(shapes).chain(self.norms.iter().map(|x| (x.path(), x.folder.clone()))).collect()
    }

    // a norm whose type, shape or material nobody defines is left out
    fn settle(&mut self) {
        let mut bad = vec![];
        let (types, shapes, mats) = (&self.types, &self.shapes, &self.mats);
        self.norms.retain(|n| {
            let why = if !types.iter().any(|t| t.word == n.typ) {
                format!("there is no type {}", n.typ)
            } else if n.shape.as_ref().is_some_and(|s| !shapes.iter().any(|x| x.word == *s && (x.folder == n.folder || x.folder == "profiles"))) {
                format!("there is no shape {} in its folder or built in", n.shape.as_deref().unwrap_or(""))
            } else if let Some(m) = std::iter::once(&n.base).chain(&n.materials).find(|m| !mats.iter().any(|x| x.name == **m)) {
                format!("there is no material {m}")
            } else {
                return true;
            };
            bad.push(format!("addons/{}: {}: {why} (it is left out)", n.folder, n.path()));
            false
        });
        self.problems.extend(bad);
    }

    /// the lines that draw the section of a size, the middle of its bounding box at 0 0
    pub(crate) fn section(&self, n: &Norm, s: &Size) -> Result<Vec<String>, String> {
        match &n.shape {
            None => Ok(s.fixed.clone()),
            Some(w) => self.shapes.iter().find(|x| x.word == *w).ok_or(format!("there is no shape {w}"))?.draw(&s.nums),
        }
    }

    /// a material by its short name, its name in the library of materials or another usual name
    pub(crate) fn mat(&self, name: &str) -> Option<&Mat> {
        self.mats.iter().find(|m| same(&m.name, name) || same(&m.material, name) || m.also.iter().any(|a| same(a, name)))
    }

    pub(crate) fn title(&self, typ: &str) -> &str {
        self.types.iter().find(|t| t.word == typ).map_or("", |t| &t.title)
    }

    pub(crate) fn find(&self, typ: &str, norm: &str) -> Option<&Norm> {
        self.norms.iter().find(|n| n.typ == typ && n.name == norm)
    }
}

/// the built-in library alone: the shapes the folders of others may use
static TREE_BUILT_IN: LazyLock<Tree> = LazyLock::new(Tree::built_in);
