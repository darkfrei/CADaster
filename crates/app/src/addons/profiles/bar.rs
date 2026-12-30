// the command profiles.bar: from the designation of a size to a bar.
//
// What the person writes names a size; what the log keeps has everything written out, the drawing
// of the section too, so a project never depends on a table or on what is switched on:
//   profiles.bar size "IPE 200" length 1500
//   profiles.bar type "beam" norm "EN 10365 IPE" size "IPE 200" length 1500 material "S235"
//     origin "centroid" outline "poly points ..." name "IPE 200 x 1500.1" exact_name
// The bar is an ordinary part (stock): sawn, drilled and cut like any other. It keeps the mark
// `Bar`, from which the cut list is made.
use super::section::{self, ORIGINS};
use super::switches::{no_material, Switches};
use super::tree::{same, tree, Norm, Size};
use crate::app::App;
use crate::doc::{short, Doc};
use crate::pairs::{self, Form, Norm as Read, Out, EXACT, REST};

/// what a bar was cut from: it stays when the part is changed
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bar {
    pub norm: String,
    pub size: String,
    /// the short name of the material it was made in, and its name in the library of materials
    pub material: (String, String),
    pub article: String,
}

pub(crate) const FORM: Form = Form {
    cmd: "profiles.bar",
    example: "profiles.bar size \"IPE 200\" length 1500   or   profiles.bar size \"RHS 100x50x5\" norm \"EN 10219-2\" material S235 length 1500 origin box_corner",
    names: &[("type", 1), ("norm", REST), ("size", REST), ("length", 1), ("material", REST), ("origin", 1), ("article", REST), ("outline", 1), ("name", REST), (EXACT, 0)],
    repeat: &["outline"],
    text: &["type", "norm", "size", "material", "origin", "article", "outline", "name"],
};

const TEXTS: [&str; 5] = ["type", "norm", "size", "material", "origin"];

fn word(p: &pairs::Pairs, n: &str) -> Option<String> {
    p.get(n).map(|v| v.join(" ").replace('"', ""))
}

fn length(p: &pairs::Pairs) -> Result<Option<f64>, String> {
    match p.one("length").map(pairs::value) {
        Some(x) if !(x.is_finite() && x > 0.0) => Err(pairs::refuse(&FORM, "length is a number above 0")),
        x => Ok(x),
    }
}

fn origin(p: &pairs::Pairs) -> Result<Option<String>, String> {
    match word(p, "origin").map(|o| crate::spelling::american(&o).into_owned()) {
        Some(o) if !ORIGINS.contains(&o.as_str()) => Err(pairs::refuse(&FORM, &format!("origin is one of {}, not {o}", ORIGINS.join(", ")))),
        o => Ok(o),
    }
}

/// the command for the project: `pos` is the text its arm profiles.bar reads
pub(crate) fn normalize(args: &[String]) -> Result<Read, String> {
    let p = pairs::parse(&FORM, args)?;
    let len = length(&p)?;
    origin(&p)?;
    let outlines: Vec<String> = p.items.iter().filter(|i| i.0 == "outline").map(|i| i.1.join(" ").replace('"', "")).collect();
    let mut o = Out::new();
    let name = word(&p, "name");
    let put = |o: &mut Out, n: &'static str, v: &str| o.put(n, vec![format!("\"{v}\"")]);
    let mut pos = format!("profiles.bar {}", len.map_or(String::from("?"), |l| format!("{l}")));
    for n in TEXTS {
        // (the value of origin is a word of the program: written as it is spelled now)
        let v = word(&p, n).map(|v| if n == "origin" { crate::spelling::american(&v).into_owned() } else { v });
        if let Some(v) = &v {
            put(&mut o, n, v);
        }
        pos += &format!(" \"{}\"", v.unwrap_or_default());
        if let ("size", Some(l)) = (n, p.get("length")) {
            o.put("length", l.clone());
        }
    }
    let article = word(&p, "article");
    if let Some(a) = &article {
        put(&mut o, "article", a);
    }
    pos += &format!(" \"{}\" \"{}\"", article.unwrap_or_default(), name.clone().unwrap_or_default());
    for l in &outlines {
        put(&mut o, "outline", l);
        pos += &format!(" \"{l}\"");
    }
    if let Some(n) = name {
        put(&mut o, "name", &n);
        if p.has(EXACT) {
            o.put(EXACT, vec![]);
        }
    }
    Ok(o.finish(FORM.cmd, pos))
}

fn near(size: &str, sw: &Switches) -> String {
    let split = |s: &str| {
        let s = s.to_lowercase().replace(' ', "");
        let at = s.find(|c: char| c.is_ascii_digit()).unwrap_or(s.len());
        let n: Vec<f64> = s[at..].split('x').map(|x| x.parse().unwrap_or(0.0)).collect();
        (s[..at].to_string(), n)
    };
    let (word, n) = split(size);
    let mut all: Vec<(f64, &str)> = vec![];
    for x in sw.norms() {
        for s in x.sizes.iter().filter(|s| sw.off(&x.typ, Some(x), Some(&s.name)).is_none()) {
            let (w, m) = split(&s.name);
            if w == word && !all.iter().any(|a| a.1 == s.name) {
                all.push(((0..n.len().max(m.len())).map(|i| (n.get(i).unwrap_or(&0.0) - m.get(i).unwrap_or(&0.0)).abs()).sum(), &s.name));
            }
        }
    }
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    match all.is_empty() {
        true => String::from("profiles.list shows the norms, profiles.list norm \"EN 10365 IPE\" the sizes"),
        false => format!("near: {}", all.iter().take(4).map(|a| a.1).collect::<Vec<_>>().join(", ")),
    }
}

/// the size a command means: the only one that is on and fits, else why not
pub(crate) fn find(app: &App, typ: Option<&str>, norm: Option<&str>, size: &str) -> Result<(&'static Norm, &'static Size), String> {
    let (t, sw) = (tree(), Switches::of(app));
    if let Some(x) = typ.filter(|x| !t.types.iter().any(|y| y.word == **x)) {
        return Err(format!("there is no type {x}; types: {}", t.types.iter().map(|y| y.word.as_str()).collect::<Vec<_>>().join(", ")));
    }
    if let Some(x) = norm.filter(|x| !t.norms.iter().any(|n| same(&n.name, x))) {
        return Err(format!("there is no norm {x}; norms: {}", t.norms.iter().map(|n| n.name.as_str()).collect::<Vec<_>>().join(", ")));
    }
    let fits = t.norms.iter().filter(|n| typ.is_none_or(|x| n.typ == x) && norm.is_none_or(|x| same(&n.name, x)));
    let all: Vec<(&Norm, &Size)> = fits.flat_map(|n| n.sizes.iter().filter(|s| same(&s.name, size)).map(move |s| (n, s))).collect();
    let on: Vec<_> = all.iter().filter(|(n, s)| sw.off(&n.typ, Some(n), Some(&s.name)).is_none()).collect();
    match (&on[..], &all[..]) {
        ([one], _) => Ok(**one),
        ([], []) => Err(format!("no profile {size}{}; {}", norm.map(|n| format!(" in {n}")).unwrap_or_default(), near(size, &sw))),
        ([], [(n, s), ..]) => Err(format!("{} ({}) is switched off in {}", s.name, n.path(), sw.off(&n.typ, Some(n), Some(&s.name)).unwrap_or_default())),
        (many, _) => {
            let names: Vec<&str> = many.iter().map(|m| m.0.name.as_str()).collect();
            let one = names.iter().all(|n| *n == names[0]);
            Err(format!("{size} is in {}: add {}", if one { many.iter().map(|m| m.0.path()).collect::<Vec<_>>().join(" and ") } else { names.join(" and ") }, if one { format!("type {}", many[0].0.typ) } else { format!("norm \"{}\"", names[0]) }))
        }
    }
}

pub(crate) struct Full {
    pub line: String,
    /// what was filled in
    pub said: Vec<String>,
    pub warning: Option<String>,
    /// the line became another command: what that means, the answer begins with it
    pub became: Option<String>,
}

/// a command with a size, everything written out. None: not this command, or it is complete
pub(crate) fn written_out(app: &App, cmd: &str) -> Option<Result<Full, String>> {
    let t = pairs::tokens(cmd);
    if t.first().map(String::as_str) != Some(FORM.cmd) {
        return None;
    }
    match pairs::parse(&FORM, &t[1..]) {
        Ok(p) if p.has("outline") => None,
        Ok(p) => Some(fill(app, &p)),
        Err(e) => Some(Err(e)),
    }
}

fn fill(app: &App, p: &pairs::Pairs) -> Result<Full, String> {
    let (len, from) = (length(p)?, origin(p)?);
    let (mut typ, mut norm) = (word(p, "type"), word(p, "norm"));
    let mut said = vec![];
    let size = match word(p, "size") {
        Some(s) => s,
        None if typ.is_none() && norm.is_none() => {
            let s = app.set.s("profiles.size").trim().to_string();
            (typ, norm) = (None, Some(app.set.s("profiles.norm").trim().to_string()));
            said.push(format!("size {s}"));
            s
        }
        None => return Err(pairs::refuse(&FORM, "size is missing")),
    };
    if let Some(n) = &mut norm {
        // a path names the type too: beam/EN 10365 IPE
        if let Some((a, b)) = n.clone().split_once('/') {
            (typ, *n) = (Some(a.to_string()), b.to_string());
        }
    }
    let (n, s) = find(app, typ.as_deref(), norm.as_deref(), &size)?;
    let sw = Switches::of(app);
    let mat = match word(p, "material") {
        Some(m) => tree().mat(&m).ok_or_else(|| no_material(&m))?,
        None => {
            said.push(format!("material {}", n.base));
            tree().mat(&n.base).ok_or_else(|| no_material(&n.base))?
        }
    };
    if let Some(w) = sw.material_off(n, &s.name, &mat.name) {
        return Err(format!("{} in {} is switched off in {w}. Switch it on: profiles.switch type {} norm \"{}\" size \"{}\" material \"{}\" on", s.name, mat.name, n.typ, n.name, s.name, mat.name));
    }
    let len = len.unwrap_or_else(|| {
        let l = app.set.n("profiles.length_mm");
        said.push(format!("length {l}"));
        l
    });
    let from = from.unwrap_or_else(|| {
        let o = app.set.s("profiles.origin").trim().to_string();
        said.push(format!("origin {o}"));
        o
    });
    let lines = tree().section(n, s).map_err(|e| format!("{}: {e}", s.name))?;
    let v = section::numbers(&lines).map_err(|e| format!("{}: {e}", s.name))?;
    // the drawing against the printed area: a wrong digit in a table is seen here
    let miss = s.area.map_or(0.0, |a| v.area / 100.0 / a - 1.0);
    let text = || format!("{}: the drawn area is {} cm2, the table addons/{} says {}", s.name, short(v.area / 100.0), n.folder, short(s.area.unwrap_or(0.0)));
    if miss.abs() > num!(relative.result_check.addons_fill_2) {
        return Err(format!("{}: not made", text()));
    }
    let o = section::origin(&v, &from);
    let mut line = format!("{} type \"{}\" norm \"{}\" size \"{}\" length {len} material \"{}\" origin \"{from}\"", FORM.cmd, n.typ, n.name, s.name, mat.name);
    if let Some(a) = &s.article {
        line += &format!(" article \"{a}\"");
    }
    for l in &lines {
        line += &format!(" outline \"{}\"", section::moved(l, o));
    }
    line += &match p.get("name") {
        Some(n) => format!(" name {}{}", n.join(" "), if p.has(EXACT) { " exact_name" } else { "" }),
        None => format!(" name \"{} x {}\"", s.name, short(len)),
    };
    Ok(Full { line, said, warning: (miss.abs() > num!(relative.result_check.addons_fill)).then(text), became: None })
}

/// the part a complete command describes. `w`: the length, type, norm, size, material, origin,
/// article, name, and the lines that draw the section
pub(crate) fn make(w: &[&str], height: f64, quality: [f64; 2], name: impl FnOnce(&str, Option<String>) -> String) -> Result<(Doc, Option<String>, String), String> {
    let [len, _, norm, size, mat, from, article, wish, lines @ ..] = w else { return Err(pairs::refuse(&FORM, "something is missing")) };
    let len: f64 = len.parse().map_err(|_| pairs::refuse(&FORM, "length is missing"))?;
    if lines.is_empty() || size.is_empty() {
        return Err(pairs::refuse(&FORM, "size and outline are missing"));
    }
    let label = format!("{size} x {}", short(len));
    let mut doc = Doc::new(&name(&label, (!wish.is_empty() && *wish != label).then(|| wish.to_string())), crate::model::WORLD, "XY");
    (doc.default_height, doc.quality) = (height, quality);
    for l in lines {
        if !matches!(l.split_whitespace().next(), Some("poly" | "rect" | "circle")) {
            return Err(format!("{label}: an outline is poly, rect or circle, not {l}"));
        }
        doc.run(l).map_err(|e| format!("{label}: {e}"))?;
    }
    doc.run(&format!("extrude height {len}")).map_err(|e| format!("{label}: {e}"))?;
    let m = tree().mat(mat).map_or((mat.to_string(), mat.to_string()), |m| (m.name.clone(), m.material.clone()));
    let material = Some(m.1.clone()).filter(|m| !m.is_empty());
    (doc.standard, doc.library) = (Some(format!("{size} x {} mm, {}{}", short(len), m.0, if norm.is_empty() { String::new() } else { format!(", {norm}") })), Some("profiles"));
    doc.bar = Some(Bar { norm: norm.to_string(), size: size.to_string(), material: m, article: article.to_string() });
    let says = format!("it stands on z = 0 along +Z, the origin is {}", match *from {
        "box_corner" => "the corner of the box around the section",
        "box_center" => "the middle of the box around the section",
        _ => "the centroid of the section",
    });
    Ok((doc, material, says))
}

/// how long the bar is now: its box along its own axis. (A mitre cut counts to its tip; a piece
/// that was fused to it counts too)
pub(crate) fn length_now(d: &Doc) -> Option<f64> {
    d.bar.as_ref()?;
    let p = d.part.as_ref()?;
    // the axis is Z of the part; a mirror image turns it
    let mut a = [0.0, 0.0, 1.0];
    if let Some((_, n)) = d.mirror {
        let l = n.iter().map(|x| x * x).sum::<f64>();
        let k = 2.0 * n[2] / l.max(num!(guard.division.mesh));
        a = [0, 1, 2].map(|i| a[i] - k * n[i]);
    }
    let (mut lo, mut hi) = (f64::MAX, f64::MIN);
    for q in &p.points {
        let x = q[0] * a[0] + q[1] * a[1] + q[2] * a[2];
        (lo, hi) = (lo.min(x), hi.max(x));
    }
    (hi > lo).then_some(hi - lo)
}
