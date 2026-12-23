// what is ON: every type, norm and size of the tree, and every material of a size. The tables
// never say it; a list of SOURCES is asked in order and the later one wins:
//   the library itself (a norm with on = false; the base material of a norm is there, every other
//   one is not), then the settings of the person (profiles.off, profiles.on).
// The settings of a TEAM will be one more source between the two: one line in `Switches::of`.
//
// An entry is a path: beam, beam/EN 10365 IPE, beam/EN 10365 IPE/IPE 200; with @S355 behind it the
// material S355 of everything below that path (nothing before the @: of all profiles). Off at any
// level hides what is below it; that keeps its own state. Of the material entries of one source
// the longest path that fits wins. A path nobody defines any more does nothing.
use super::tree::{same, tree, Norm};
use crate::app::App;
use crate::pairs::{self, Form, NO, REST};

pub(crate) const OFF: &str = "profiles.off";
pub(crate) const ON: &str = "profiles.on";

struct Source {
    says: &'static str,
    on: Vec<String>,
    off: Vec<String>,
}

pub(crate) struct Switches {
    sources: Vec<Source>,
}

fn entries(app: &App, key: &str) -> Vec<String> {
    app.set.s(key).split(';').map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect()
}

impl Switches {
    pub(crate) fn of(app: &App) -> Switches {
        // (the settings of a team come here, before those of the person)
        Switches { sources: vec![Source { says: "your settings", on: entries(app, ON), off: entries(app, OFF) }] }
    }

    // what the sources say of exactly this entry: on or off, and where; the last one wins
    fn said(&self, path: &str) -> Option<(bool, String)> {
        self.sources.iter().rev().find_map(|s| {
            let has = |l: &[String]| l.iter().any(|p| p == path);
            match (has(&s.off), has(&s.on)) {
                (true, _) => Some((false, format!("{}, {OFF}: {path}", s.says))),
                (_, true) => Some((true, format!("{}, {ON}: {path}", s.says))),
                _ => None,
            }
        })
    }

    /// is this entry on? None: yes; else where it was switched off. `norm` None: the type alone
    pub(crate) fn off(&self, typ: &str, norm: Option<&Norm>, size: Option<&str>) -> Option<String> {
        let no = |path: &str| self.said(path).filter(|s| !s.0).map(|s| s.1);
        if let Some(w) = no(typ) {
            return Some(w);
        }
        let n = norm?;
        match self.said(&n.path()) {
            Some((false, w)) => return Some(w),
            None if !n.on => return Some(format!("the library addons/{}, which starts it switched off", n.folder)),
            _ => {}
        }
        size.and_then(|s| no(&format!("{}/{s}", n.path())))
    }

    /// the same for a material (its short name) of a size
    pub(crate) fn material_off(&self, n: &Norm, size: &str, mat: &str) -> Option<String> {
        let paths = [format!("{}/{size}@{mat}", n.path()), format!("{}@{mat}", n.path()), format!("{}@{mat}", n.typ), format!("@{mat}")];
        for s in self.sources.iter().rev() {
            for p in &paths {
                if s.off.contains(p) {
                    return Some(format!("{}, {OFF}: {p}", s.says));
                }
                if s.on.contains(p) {
                    return None;
                }
            }
        }
        (n.base != mat).then(|| format!("the library: only the material of the norm, {}, is on until you switch on another one", n.base))
    }

    /// the materials a size can be made in now
    pub(crate) fn materials(&self, n: &Norm, size: &str) -> Vec<&'static str> {
        tree().mats.iter().map(|m| m.name.as_str()).filter(|m| self.material_off(n, size, m).is_none()).collect()
    }

    /// the norms that are on, in the order of the types
    pub(crate) fn norms(&self) -> Vec<&'static Norm> {
        let t = tree();
        t.types.iter().flat_map(|x| t.norms.iter().filter(move |n| n.typ == x.word)).filter(|n| self.off(&n.typ, Some(n), None).is_none() && n.sizes.iter().any(|s| self.off(&n.typ, Some(n), Some(&s.name)).is_none())).collect()
    }
}

pub(crate) const FORM: Form = Form {
    cmd: "profiles.switch",
    example: "profiles.switch norm \"EN 10365 UPE\" off   or   profiles.switch size \"UPN 100\" material A2 on   or   profiles.switch type tee off",
    names: &[("type", 1), ("norm", REST), ("size", REST), ("material", REST), ("on", 0), ("off", 0)],
    repeat: NO,
    text: &["type", "norm", "size", "material"],
};

/// profiles.switch [type ..] [norm ..] [size ..] [material ..] on|off: what is switched is the
/// material when one is named, else the size, the norm, the type
pub(crate) fn command(app: &mut App, args: &[String]) -> Result<String, String> {
    let p = pairs::parse(&FORM, args)?;
    let on = match (p.has("on"), p.has("off")) {
        (true, false) => true,
        (false, true) => false,
        _ => return Err(pairs::refuse(&FORM, "say on or off")),
    };
    let word = |n: &str| p.get(n).map(|v| v.join(" ").replace('"', ""));
    let (typ, norm, size, mat) = (word("type"), word("norm"), word("size"), word("material"));
    let t = tree();
    if let Some(x) = typ.as_ref().filter(|x| !t.types.iter().any(|y| y.word == **x)) {
        return Err(format!("there is no type {x}; types: {}", t.types.iter().map(|y| y.word.as_str()).collect::<Vec<_>>().join(", ")));
    }
    // the nodes that fit what was named
    let mut found: Vec<(String, &Norm, Option<&str>)> = vec![];
    for n in t.norms.iter().filter(|n| typ.as_ref().is_none_or(|x| n.typ == *x) && norm.as_ref().is_none_or(|x| same(&n.name, x))) {
        match &size {
            Some(s) => found.extend(n.sizes.iter().filter(|z| same(&z.name, s)).map(|z| (format!("{}/{}", n.path(), z.name), n, Some(z.name.as_str())))),
            None => found.push((n.path(), n, None)),
        }
    }
    let path = match (&typ, &norm, &size) {
        (Some(x), None, None) => x.clone(),
        (None, None, None) if mat.is_some() => String::new(),
        (None, None, None) => return Err(pairs::refuse(&FORM, "name a type, a norm, a size or a material")),
        _ => match &found[..] {
            [one] => one.0.clone(),
            [] => return Err(format!("no profile is called {}", [&norm, &size].into_iter().flatten().cloned().collect::<Vec<_>>().join(", "))),
            many => return Err(format!("that is there {} times ({}): add type or norm", many.len(), many.iter().map(|f| f.0.as_str()).collect::<Vec<_>>().join(", "))),
        },
    };
    let entry = match &mat {
        None => path,
        Some(m) => format!("{path}@{}", t.mat(m).ok_or_else(|| no_material(m))?.name),
    };
    let (mut offs, mut ons) = (entries(app, OFF), entries(app, ON));
    offs.retain(|e| *e != entry);
    ons.retain(|e| *e != entry);
    // without an entry of its own: is it as wished then? A material entry is always written, it
    // may stand against one of a shorter path
    let bare = mat.is_none() && on != found.first().is_some_and(|f| f.2.is_none() && !f.1.on && entry == f.0);
    if !(bare && on) {
        if on { ons.push(entry.clone()) } else { offs.push(entry.clone()) }
    }
    for (key, list) in [(OFF, offs), (ON, ons)] {
        app.store_setting(key, &list.join("; "))?;
    }
    super::panel::settle(app);
    Ok(format!("profiles: {} is {} ({}, addons/profiles/settings-profiles.lua)", if entry.starts_with('@') { format!("the material {}", &entry[1..]) } else { entry }, if on { "on" } else { "off" }, if on { ON } else { OFF }))
}

pub(crate) fn no_material(m: &str) -> String {
    format!("there is no material {m} for profiles; it is one of {}", tree().mats.iter().map(|m| m.name.as_str()).collect::<Vec<_>>().join(", "))
}
