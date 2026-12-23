// what is written as a list: profiles.list (for scripts and MCP), the table of the sizes of one
// norm (beside the panel) and the cut list of the project. Both tables are only read: the sizes
// come from the library, the cut list from the parts.
use super::bar::length_now;
use super::section;
use super::switches::Switches;
use super::tree::{same, tree, Norm, Size};
use crate::app::App;
use crate::doc::{short, Doc};
use crate::pairs::{self, Form, NO, REST};
use crate::project::Kind;
use crate::tables::{Field, Row, Rows, TableImpl};

pub(crate) const TABLES: &[&dyn TableImpl] = &[&Sizes, &CutList];

pub(crate) const FORM: Form = Form { cmd: "profiles.list", example: "profiles.list   or   profiles.list type channel   or   profiles.list norm \"EN 10365 IPE\"", names: &[("type", 1), ("norm", REST)], repeat: NO, text: &["type", "norm"] };

/// kg per metre: as the table prints it, else from the drawn area and the material of the norm
pub(crate) fn per_metre(app: &App, n: &Norm, s: &Size) -> Option<f64> {
    s.mass.or_else(|| {
        let v = section::numbers(&tree().section(n, s).ok()?).ok()?;
        Some(v.area * app.lib.material(&tree().mat(&n.base)?.material)?.density / 1000.0)
    })
}

/// profiles.list: the norms, or the sizes of the norms that fit
pub(crate) fn list(app: &App, args: &[String]) -> Result<String, String> {
    let p = pairs::parse(&FORM, args)?;
    let word = |n: &str| p.get(n).map(|v| v.join(" ").replace('"', ""));
    let (typ, norm) = (word("type"), word("norm"));
    let (t, sw) = (tree(), Switches::of(app));
    let mut out = vec![];
    for n in t.norms.iter().filter(|n| typ.as_ref().is_none_or(|x| n.typ == *x) && norm.as_ref().is_none_or(|x| same(&n.name, x))) {
        let off = sw.off(&n.typ, Some(n), None).map(|w| format!("  OFF in {w}")).unwrap_or_default();
        out.push(format!("{} | {} | {}, {}{} | {} sizes, {}{off}", n.typ, n.name, t.title(&n.typ), n.title, if n.series { " (series)" } else { "" }, n.sizes.len(), if n.by.is_empty() { "-" } else { &n.by }));
        if norm.is_some() {
            for s in &n.sizes {
                let nums: Vec<String> = s.nums.iter().map(|(k, x)| format!("{k} {}", short(*x))).collect();
                let off = sw.off(&n.typ, Some(n), Some(&s.name)).map(|w| format!("  OFF in {w}")).unwrap_or_default();
                let made: Vec<String> = std::iter::once(&n.base).chain(&n.materials).map(|m| format!("{m}{}", if sw.material_off(n, &s.name, m).is_some() { " (off)" } else { "" })).collect();
                out.push(format!("  \"{}\"  {}  {} kg/m  {}{off}", s.name, nums.join(" "), per_metre(app, n, s).map(short).unwrap_or_default(), made.join(", ")));
            }
        }
    }
    match out.is_empty() {
        true => Err(format!("no norm fits; types: {}", t.types.iter().map(|x| x.word.as_str()).collect::<Vec<_>>().join(", "))),
        false => Ok(out.join("\n")),
    }
}

/// one line of the cut list: equal pieces
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Piece {
    pub size: String,
    pub norm: String,
    pub material: String,
    pub length: f64,
    pub count: usize,
    /// kg of all of them, as they are now (with their holes and cuts)
    pub mass: Option<f64>,
}

/// all bars of the project, instances too, equal ones together
pub(crate) fn pieces(app: &App) -> Vec<Piece> {
    let mut v: Vec<Piece> = vec![];
    for i in 0..app.project.nodes.len() {
        let Kind::Part(d) = &app.project.nodes[app.project.owner(i)].kind else { continue };
        let (Some(b), Some(length)) = (&d.bar, length_now(d)) else { continue };
        let material = match app.project.words_of(i).material.as_deref() {
            Some(m) if m == b.material.1 => b.material.0.clone(),
            Some(m) => tree().mat(m).map_or(m.to_string(), |x| x.name.clone()),
            None => String::from("-"),
        };
        let mass = app.mass_of(i).map(|m| m.0 / 1000.0);
        match v.iter_mut().find(|p| p.size == b.size && p.norm == b.norm && p.material == material && (p.length - length).abs() < 5e-4) {
            Some(p) => (p.count, p.mass) = (p.count + 1, p.mass.zip(mass).map(|(a, b)| a + b)),
            None => v.push(Piece { size: b.size.clone(), norm: b.norm.clone(), material, length, count: 1, mass }),
        }
    }
    v.sort_by(|a, b| (&a.norm, crate::project::natural(&a.size), &a.material).cmp(&(&b.norm, crate::project::natural(&b.size), &b.material)).then(b.length.total_cmp(&a.length)));
    v
}

const CUT: &[&str] = &["pos", "size", "norm", "material", "length mm", "count", "total m", "mass kg"];

fn cut_cells(app: &App) -> Vec<Vec<String>> {
    pieces(app).iter().enumerate().map(|(i, p)| vec![(i + 1).to_string(), p.size.clone(), p.norm.clone(), p.material.clone(), short(p.length), p.count.to_string(), short(p.length * p.count as f64 / 1000.0), p.mass.map(short).unwrap_or_default()]).collect()
}

/// profiles.cutlist: the cut list as text, and the sums
pub(crate) fn cutlist(app: &App) -> String {
    let all = pieces(app);
    if all.is_empty() {
        return String::from("cut list: the project has no bars (profiles.bar makes one)");
    }
    let mut out = vec![CUT.join(" | ")];
    out.extend(cut_cells(app).iter().map(|c| c.join(" | ")));
    let mass: f64 = all.iter().filter_map(|p| p.mass).sum();
    let none = all.iter().filter(|p| p.mass.is_none()).count();
    out.push(format!("{} pieces, {} m, {} kg{}", all.iter().map(|p| p.count).sum::<usize>(), short(all.iter().map(|p| p.length * p.count as f64 / 1000.0).sum()), short(mass), if none > 0 { format!(" (without {none} lines that have no known material)") } else { String::new() }));
    out.push(String::from("length: the box of the piece along the axis of the bar, as it is now; mass: of the piece as it is now"));
    out.join("\n")
}

fn fixed<T>(what: &str) -> Result<T, String> {
    Err(format!("{what} is only read here"))
}

/// the sizes of the norm the panel has (or the one of the settings)
struct Sizes;

fn shown(app: &App) -> Option<&'static Norm> {
    let sw = Switches::of(app);
    let own = app.bars().and_then(|o| tree().find(&o.typ, &o.norm));
    own.or_else(|| sw.norms().into_iter().find(|n| same(&n.name, app.set.s("profiles.norm")))).or_else(|| sw.norms().first().copied())
}

impl TableImpl for Sizes {
    fn name(&self) -> &'static str {
        "profiles"
    }
    fn kind(&self) -> &'static str {
        "profile_size"
    }
    fn title(&self) -> &'static str {
        "Profile sizes"
    }
    fn file(&self, app: &App) -> String {
        shown(app).map_or(String::from("addons\\profiles"), |n| format!("addons\\{}, {}", n.folder, n.path()))
    }
    fn rows(&self, app: &App) -> Result<Rows, String> {
        let Some(n) = shown(app) else { return Err(String::from("all profiles are switched off")) };
        let sw = Switches::of(app);
        let mut columns = vec![String::from("size")];
        columns.extend(n.columns().iter().map(|c| c.to_string()));
        columns.push(String::from("kg/m"));
        let on = n.sizes.iter().filter(|s| sw.off(&n.typ, Some(n), Some(&s.name)).is_none());
        let rows = on.map(|s| Row { page: 0, key: s.name.clone(), cells: [vec![s.name.clone()], s.nums.iter().map(|x| short(x.1)).collect(), vec![per_metre(app, n, s).map(short).unwrap_or_default()]].concat(), preferred: true, standard: n.folder == "profiles" }).collect();
        Ok(Rows { pages: vec![n.name.clone()], columns, rows })
    }
    fn uses(&self, app: &App, d: &Doc) -> Vec<String> {
        d.bar.iter().filter(|b| shown(app).is_some_and(|n| n.name == b.norm)).map(|b| b.size.clone()).collect()
    }
    fn fields(&self) -> Vec<Field> {
        vec![]
    }
    fn values(&self, _: &App, _: &str) -> Vec<String> {
        vec![]
    }
    fn prefer(&self, _: &mut App, _: &str, _: bool) -> Result<String, String> {
        fixed("the table of a norm (profiles.switch size \"...\" off takes a size out)")
    }
    fn add(&self, _: &mut App, _: &[(String, String)]) -> Result<String, String> {
        fixed("the table of a norm (own sizes: a folder addons\\profiles-<name>)")
    }
    fn edit(&self, _: &mut App, _: &str, _: &[(String, String)]) -> Result<String, String> {
        fixed("the table of a norm (own sizes: a folder addons\\profiles-<name>)")
    }
    fn remove(&self, _: &mut App, _: &str) -> Result<String, String> {
        fixed("the table of a norm (profiles.switch size \"...\" off takes a size out)")
    }
    fn current(&self, app: &App) -> Option<String> {
        app.bars().map(|o| o.size.clone())
    }
    fn plain(&self) -> bool {
        true
    }
}

struct CutList;

impl TableImpl for CutList {
    fn name(&self) -> &'static str {
        "cutlist"
    }
    fn kind(&self) -> &'static str {
        "cutlist"
    }
    fn title(&self) -> &'static str {
        "Cut list"
    }
    fn file(&self, _: &App) -> String {
        String::from("the bars of this project")
    }
    fn rows(&self, app: &App) -> Result<Rows, String> {
        let rows = cut_cells(app).into_iter().map(|cells| Row { page: 0, key: cells[0].clone(), cells, preferred: true, standard: true }).collect();
        Ok(Rows { pages: vec![String::from("Cut list")], columns: CUT.iter().map(|c| c.to_string()).collect(), rows })
    }
    fn uses(&self, _: &App, _: &Doc) -> Vec<String> {
        vec![]
    }
    fn fields(&self) -> Vec<Field> {
        vec![]
    }
    fn values(&self, _: &App, _: &str) -> Vec<String> {
        vec![]
    }
    fn prefer(&self, _: &mut App, _: &str, _: bool) -> Result<String, String> {
        fixed("the cut list")
    }
    fn add(&self, _: &mut App, _: &[(String, String)]) -> Result<String, String> {
        fixed("the cut list")
    }
    fn edit(&self, _: &mut App, _: &str, _: &[(String, String)]) -> Result<String, String> {
        fixed("the cut list")
    }
    fn remove(&self, _: &mut App, _: &str) -> Result<String, String> {
        fixed("the cut list")
    }
    fn current(&self, _: &App) -> Option<String> {
        None
    }
    fn plain(&self) -> bool {
        true
    }
}
