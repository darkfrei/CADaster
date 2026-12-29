//! WHAT A PARAMETER OF A CODE MAY BE, and the tables a code reads (code.rs; docs/spec-cdc.md, section 2).
//!
//!     params.what = choose { "track", "link", "wheel" }            one of a list; the first is the default
//!     params.pitch = number { 12, min = 11, max = 40, step = 1 }   a number with limits
//!     local rows = rows_of("pins")                                 the rows of a table of an add-on, or of a file beside the code
//!
//! `choose` and `number` only pack what they are given (code_prelude.lua, where `lookup` and `column` are too). Here it is read, and
//! the value is judged AT THE DECLARATION, wherever it comes from: --param, the form, param:set, run, a language model.
use super::{plain, text_of, Shown};
use crate::params_form::bare;
use crate::app::App;
use crate::luaml;
use mlua::{Lua, Table, Value};
use std::path::Path;

/// the values a list of a refusal shows; more are only counted
const SHOWN_MOST: usize = 12;

/// the limits of a number
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Limits {
    pub min: Option<f64>,
    pub max: Option<f64>,
    pub step: Option<f64>,
    pub whole: bool,
    /// the steps are counted from here: min, without one the default
    from: f64,
}

/// what a parameter may be, beyond its kind
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Rule {
    /// the values of a list, as a command says them ("\"link\"", "8", "true"); empty: no list
    pub choices: Vec<String>,
    /// beside the list a text of the person's own is taken
    pub other: bool,
    pub limits: Option<Limits>,
}

/// two values as near as the sums of doubles bring them
fn same(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

impl Limits {
    pub(crate) fn takes(&self, v: f64) -> bool {
        let below = self.min.is_some_and(|m| v < m && !same(v, m));
        let above = self.max.is_some_and(|m| v > m && !same(v, m));
        let off_step = self.step.is_some_and(|s| {
            let k = (v - self.from) / s;
            (k - k.round()).abs() > 1e-6
        });
        v.is_finite() && !below && !above && !off_step && (!self.whole || same(v, v.round()))
    }

    /// "11 to 40, step 1", "at least 5", "a whole number from 5 to 20"
    pub(crate) fn words(&self) -> String {
        let mut range = match (self.min, self.max) {
            (Some(a), Some(b)) => format!("{} to {}", plain(a), plain(b)),
            (Some(a), None) => format!("at least {}", plain(a)),
            (None, Some(b)) => format!("at most {}", plain(b)),
            (None, None) => String::new(),
        };
        if self.whole {
            let from = if self.min.is_some() && self.max.is_some() { " from " } else if range.is_empty() { "" } else { ", " };
            range = format!("a whole number{from}{range}");
        }
        if let Some(s) = self.step {
            let comma = if range.is_empty() { "" } else { ", " };
            range = format!("{range}{comma}step {}", plain(s));
        }
        range
    }

    /// "pitch = 5: from 11 to 40"
    pub(crate) fn refusal(&self, name: &str, v: f64) -> String {
        let from = if !self.whole && self.min.is_some() && self.max.is_some() { "from " } else { "" };
        format!("{name} = {}: {from}{}", plain(v), self.words())
    }
}

/// "track, link, wheel", a long list shortened
pub(crate) fn listed(choices: &[String]) -> String {
    let shown: Vec<String> = choices.iter().take(SHOWN_MOST).map(|c| bare(c)).collect();
    let more = if choices.len() > SHOWN_MOST { format!(" ... ({} in all)", choices.len()) } else { String::new() };
    shown.join(", ") + &more
}

fn number_in(v: &Value) -> Option<f64> {
    match v {
        Value::Integer(n) => Some(*n as f64),
        Value::Number(n) if n.is_finite() => Some(*n),
        _ => None,
    }
}

/// are two values of Lua the same value of the same kind
fn equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::String(a), Value::String(b)) => a.as_bytes() == b.as_bytes(),
        (Value::Boolean(a), Value::Boolean(b)) => a == b,
        _ => number_in(a).zip(number_in(b)).is_some_and(|(a, b)| same(a, b)),
    }
}

fn kind(v: &Value) -> &'static str {
    match v {
        Value::Integer(_) | Value::Number(_) => "a number",
        Value::String(_) => "a text",
        Value::Boolean(_) => "true or false",
        _ => "",
    }
}

fn a_kind(v: &Value) -> &'static str {
    match kind(v) {
        "" => "something else",
        k => k,
    }
}

/// is a value what `choose` or `number` gave: then its word and its two arguments
pub(crate) fn spec(v: &Value) -> Option<(String, Value, Value)> {
    let Value::Table(t) = v else { return None };
    (t.metatable()?.raw_get::<Option<String>>("__name").ok()?.as_deref() == Some("param_spec")).then_some(())?;
    Some((t.raw_get(1).ok()?, t.raw_get(2).ok()?, t.raw_get(3).ok()?))
}

// the names of a table beside its list
fn named(t: &Table) -> Vec<(String, Value)> {
    let n = t.raw_len() as i64;
    let mut out: Vec<(String, Value)> = t
        .pairs::<Value, Value>()
        .flatten()
        .filter(|(k, _)| !matches!(k, Value::Integer(i) if *i >= 1 && *i <= n))
        .map(|(k, v)| (k.to_string().unwrap_or_default(), v))
        .collect();
    out.sort_by(|a, b| a.0.cmp(&b.0));
    out
}

/// `params.name = choose { ... }` or `number { ... }`: the value that counts (the default, or what was said from outside) and its
/// line of the table
pub(crate) fn declared(name: &str, word: &str, first: &Value, more: &Value, given: &Value) -> Result<(Value, Shown), String> {
    match word {
        "choose" => choose(name, first, more, given),
        _ => number(name, first, given),
    }
}

fn choose(name: &str, first: &Value, more: &Value, given: &Value) -> Result<(Value, Shown), String> {
    let head = format!("params.{name}: choose");
    let how = "choose { \"a\", \"b\" }";
    let Value::Table(list) = first else { return Err(format!("{head} takes a list of values: {how}")) };
    let (mut default, mut other) = (Value::Nil, false);
    let mut words = named(list);
    match more {
        Value::Nil => {}
        Value::Table(t) if t.raw_len() == 0 => words.extend(named(t)),
        _ => return Err(format!("{head}(list, {{ default = ..., other = true }}): the second value is a table of names")),
    }
    for (k, v) in words {
        match (k.as_str(), v) {
            ("default", v) => default = v,
            ("other", Value::Boolean(b)) => other = b,
            ("other", _) => return Err(format!("{head}: other is true or false")),
            _ => return Err(format!("{head} has no name {k}; it takes a list of values, default and other")),
        }
    }
    let mut values: Vec<Value> = vec![];
    for i in 1..=list.raw_len() {
        let v: Value = list.raw_get(i).map_err(|e| e.to_string())?;
        if kind(&v).is_empty() || matches!(v, Value::Number(n) if !n.is_finite()) {
            return Err(format!("{head}: a list holds texts, numbers, true or false, and value {i} is {}", a_kind(&v)));
        }
        if !values.iter().any(|x| equal(x, &v)) {
            values.push(v);
        }
    }
    let Some(start) = values.first().cloned() else { return Err(format!("{head} needs a list of values: {how}")) };
    let choices: Vec<String> = values.iter().map(text_of).collect();
    let own = |v: &Value| values.iter().find(|x| equal(x, v)).cloned().or_else(|| (other && matches!(v, Value::String(_))).then(|| v.clone()));
    let start = match default {
        Value::Nil => start,
        d => own(&d).ok_or_else(|| format!("{head}: default = {} is not in the list: {}", bare(&text_of(&d)), listed(&choices)))?,
    };
    let value = match given {
        Value::Nil => start.clone(),
        g => match own(g) {
            Some(v) => v,
            // (no value of this kind would be taken: the kind is the mistake)
            None if !values.iter().any(|x| kind(x) == kind(g)) || other => {
                let quoted = if kind(&start) == "a text" && matches!(g, Value::Integer(_) | Value::Number(_)) { ": write it in quotes" } else { "" };
                return Err(format!("the parameter {name} is {} (here {}), and it was given {}{quoted}", kind(&start), text_of(&start), a_kind(g)));
            }
            None => return Err(format!("{name} = {}: it is one of: {}", text_of(g), listed(&choices))),
        },
    };
    let rule = Rule { choices, other, limits: None };
    let shown = Shown { name: name.to_string(), start: text_of(&start), value: text_of(&value), rule, ..Default::default() };
    Ok((value, shown))
}

fn number(name: &str, first: &Value, given: &Value) -> Result<(Value, Shown), String> {
    let head = format!("params.{name}: number");
    let how = "number { 12, min = 1, max = 40, step = 1, whole = true }";
    let Value::Table(t) = first else { return Err(format!("{head} takes a table: {how}")) };
    let start: Value = t.raw_get(1).map_err(|e| e.to_string())?;
    if t.raw_len() != 1 {
        return Err(format!("{head} takes one default and names: {how}"));
    }
    if number_in(&start).is_none() {
        return Err(format!("{head}: the default is a finite number, and it is {}", a_kind(&start)));
    }
    let mut limits = Limits::default();
    for (k, v) in named(t) {
        if k == "whole" {
            let Value::Boolean(b) = v else { return Err(format!("{head}: whole is true or false")) };
            limits.whole = b;
            continue;
        }
        let slot = match k.as_str() {
            "min" => &mut limits.min,
            "max" => &mut limits.max,
            "step" => &mut limits.step,
            _ => return Err(format!("{head} has no name {k}; it takes the default, min, max, step and whole")),
        };
        *slot = Some(number_in(&v).ok_or_else(|| format!("{head}: {k} is a finite number, and it is {}", a_kind(&v)))?);
    }
    if limits.step.is_some_and(|s| s <= 0.0) {
        return Err(format!("{head}: step is above 0"));
    }
    if let (Some(a), Some(b)) = (limits.min, limits.max) {
        if a > b {
            return Err(format!("{head}: min = {} is above max = {}", plain(a), plain(b)));
        }
    }
    limits.from = limits.min.or(number_in(&start)).unwrap_or(0.0);
    let value = match given {
        Value::Nil => start.clone(),
        g if number_in(g).is_some() => g.clone(),
        g => return Err(format!("the parameter {name} is a number (here {}), and it was given {}", text_of(&start), a_kind(g))),
    };
    // (the default is judged too: a formula may leave the limits)
    for v in [&value, &start].into_iter().filter_map(number_in) {
        if !limits.takes(v) {
            return Err(limits.refusal(name, v));
        }
    }
    let rule = Rule { limits: Some(limits), ..Default::default() };
    let shown = Shown { name: name.to_string(), start: text_of(&start), value: text_of(&value), rule, ..Default::default() };
    Ok((value, shown))
}

/// the lists and limits of the parameters, a line each, for a language model (mcp.rs `cad_code`); empty: none has any
pub(crate) fn told(params: &[Shown]) -> String {
    let line = |p: &Shown| {
        let all: Vec<&str> = p.rule.choices.iter().map(String::as_str).collect();
        match (&p.rule.limits, all.is_empty()) {
            (Some(l), _) => Some(format!("{} = {}   {}", p.name, p.value, l.words())),
            (None, false) => Some(format!("{} = {}   one of: {}{}", p.name, p.value, all.join(", "), if p.rule.other { ", or another text" } else { "" })),
            (None, true) => None,
        }
    };
    params.iter().filter_map(line).collect::<Vec<_>>().join("\n")
}

// ---------------------------------------------------------------- tables

/// a value of a table file as Lua has it
fn lua_value(lua: &Lua, v: &luaml::Value) -> mlua::Result<Value> {
    Ok(match v {
        luaml::Value::Bool(b) => Value::Boolean(*b),
        luaml::Value::Str(s) => Value::String(lua.create_string(s)?),
        luaml::Value::Num(n) if n.fract() == 0.0 && n.abs() < 9e15 => Value::Integer(*n as i64),
        luaml::Value::Num(n) => Value::Number(*n),
        luaml::Value::Table(t) => Value::Table(lua_table(lua, t)?),
        luaml::Value::Nil => Value::Nil,
    })
}

fn lua_table(lua: &Lua, t: &luaml::Table) -> mlua::Result<Table> {
    let out = lua.create_table()?;
    for (i, v) in t.list.iter().enumerate() {
        out.raw_set(i + 1, lua_value(lua, v)?)?;
    }
    for (k, v) in &t.named {
        out.raw_set(k.as_str(), lua_value(lua, v)?)?;
    }
    Ok(out)
}

/// the rows of a list, without those that are switched off (off = true)
fn rows_in(list: &[luaml::Value], whose: &str) -> Result<Vec<luaml::Table>, String> {
    let mut out = vec![];
    for (n, v) in list.iter().enumerate() {
        let luaml::Value::Table(row) = v else { return Err(format!("{whose}: row {} is not a table {{ ... }}", n + 1)) };
        if !crate::library::is_off(row) {
            out.push(row.clone());
        }
    }
    Ok(out)
}

/// the rows of a table file beside the code: `return { {...}, ... }`, or `name = { {...}, ... }` (several: the second value names one)
fn file_rows(dir: &Path, name: &str, table: Option<&str>) -> Result<Vec<luaml::Table>, String> {
    let file = dir.join(name);
    let text = std::fs::read_to_string(&file).map_err(|e| {
        let there: Vec<String> = std::fs::read_dir(file.parent().unwrap_or(dir)).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| n.to_lowercase().ends_with(".lua")).collect();
        match e.kind() {
            std::io::ErrorKind::NotFound => {
                let near = crate::verbs::nearest(name, there.iter().map(String::as_str)).map_or(String::new(), |n| format!("; is it {n}?"));
                format!("there is no file {name} beside the code{near}")
            }
            _ => format!("{name}: {e}"),
        }
    })?;
    let root = luaml::read(&text).map_err(|e| format!("{name}: {e}"))?;
    let tables: Vec<(&str, &luaml::Table)> = root.named.iter().filter_map(|(k, v)| match v {
        luaml::Value::Table(t) if t.list.iter().any(|x| matches!(x, luaml::Value::Table(_))) => Some((k.as_str(), t)),
        _ => None,
    }).collect();
    let names = tables.iter().map(|t| t.0).collect::<Vec<_>>().join(", ");
    let list = match table {
        Some(want) => &tables.iter().find(|t| t.0 == want).ok_or_else(|| format!("{name} has no table {want}{}", if names.is_empty() { String::new() } else { format!("; there are: {names}") }))?.1.list,
        None if !root.list.is_empty() => &root.list,
        None => match tables[..] {
            [(_, t)] => &t.list,
            [] => return Err(format!("{name} holds no rows: it is written return {{ {{ size = \"M6\" }}, ... }} or sizes = {{ {{ ... }}, ... }}")),
            _ => return Err(format!("{name} holds several tables: {names}; name one: rows_of(\"{name}\", \"{}\")", tables[0].0)),
        },
    };
    rows_in(list, name)
}

/// the tables of the add-ons: the name, the add-on, the file
fn catalog() -> Vec<(&'static str, &'static str, crate::library_edit::Kind)> {
    let of = |a: &&'static crate::addons::Addon| {
        // (the sheet file calls its table "sheets", the command `table` calls it "thickness")
        a.files.iter().map(|k| (if *k == crate::library_edit::Kind::Sheet { "thickness" } else { k.table() }, a.name, *k)).collect::<Vec<_>>()
    };
    crate::addons::ADDONS.iter().flat_map(of).collect()
}

/// the rows of the sizes of one norm of the profiles, those that are not switched off
fn profile_rows(app: &App, norm: Option<&str>) -> Result<Vec<luaml::Table>, String> {
    use crate::addons::profiles;
    let off = profiles::switches::Switches::of(app);
    let norms = off.norms();
    let names = || norms.iter().map(|n| n.name.as_str()).collect::<Vec<_>>().join(", ");
    let Some(want) = norm else { return Err(format!("the profiles have a table for each norm; name one: rows_of(\"profiles\", \"{}\"). There are: {}", norms.first().map_or("", |n| &n.name), names())) };
    let n = norms.iter().find(|n| profiles::tree::same(&n.name, want) || profiles::tree::same(&n.path(), want)).ok_or_else(|| format!("the profiles have no norm {want}; there are: {}", names()))?;
    let rows = n.sizes.iter().filter(|s| off.off(&n.typ, Some(n), Some(&s.name)).is_none()).map(|s| {
        let mut row = luaml::Table { named: vec![(String::from("size"), luaml::Value::Str(s.name.clone()))], ..Default::default() };
        let more = [("area", s.area), ("mass", s.mass)].into_iter().filter_map(|(k, v)| v.map(|v| (k, v)));
        row.named.extend(s.nums.iter().copied().chain(more).map(|(k, v)| (k.to_string(), luaml::Value::Num(v))));
        row.named.extend(s.article.iter().map(|a| (String::from("article"), luaml::Value::Str(a.clone()))));
        row
    });
    Ok(rows.collect())
}

/// the rows of a table of an add-on
fn addon_rows(app: &App, name: &str, table: Option<&str>) -> Result<Vec<luaml::Table>, String> {
    let on = |a: &str| crate::addons::is_on(app, a).then_some(()).ok_or_else(|| crate::addons::off_line(a).trim_start_matches("! ").to_string());
    if name == "profiles" {
        on("profiles")?;
        return profile_rows(app, table);
    }
    if let Some(t) = table {
        return Err(format!("the table {name} is one table and takes no second name ({t}); a second name is for a file and for profiles"));
    }
    let all = catalog();
    // (the plain name, or add-on/name when two add-ons call a table the same)
    let found: Vec<_> = all.iter().filter(|c| c.0 == name || name.split_once('/').is_some_and(|(a, t)| a == c.1 && t == c.0)).collect();
    match found[..] {
        [(_, owner, kind)] => {
            on(owner)?;
            let text = crate::settings_window::read_text(app, *kind)?;
            let root = luaml::read(&text).map_err(|e| format!("{}: {e}", kind.place(&app.set)))?;
            let list = &root.table(kind.table()).ok_or_else(|| format!("{}: the table {} = {{ ... }} is missing", kind.place(&app.set), kind.table()))?.list;
            rows_in(list, &kind.place(&app.set))
        }
        [] => {
            let offered: Vec<&str> = all.iter().filter(|c| crate::addons::is_on(app, c.1)).map(|c| c.0).chain(crate::addons::is_on(app, "profiles").then_some("profiles")).collect();
            let near = crate::verbs::nearest(name, offered.iter().copied()).map_or(String::new(), |n| format!("; is it {n}?"));
            Err(format!("there is no table \"{name}\"{near}{} there are: {}. A name that ends in .lua is a file beside the code", if near.is_empty() { ";" } else { "" }, offered.join(", ")))
        }
        _ => Err(format!("several add-ons have a table {name}: {}", found.iter().map(|c| format!("{}/{}", c.1, c.0)).collect::<Vec<_>>().join(", "))),
    }
}

/// `rows_of(name [, table])` of a code whose folder is `dir`
pub(crate) fn rows_of(app: &App, lua: &Lua, dir: &Path, name: &Value, table: &Value) -> Result<Value, String> {
    let how = "rows_of(\"pins\") or rows_of(\"sizes.lua\")";
    let Value::String(name) = name else { return Err(format!("rows_of takes the name of a table in quotes: {how}")) };
    let name = name.to_string_lossy();
    let table = match table {
        Value::Nil => None,
        Value::String(t) => Some(t.to_string_lossy()),
        _ => return Err(format!("rows_of takes names in quotes: {how}")),
    };
    let rows = match name.to_lowercase().ends_with(".lua") {
        true => file_rows(dir, &name, table.as_deref()),
        false => addon_rows(app, &name, table.as_deref()),
    }
    .map_err(|e| format!("rows_of: {e}"))?;
    let out = lua.create_table().map_err(|e| e.to_string())?;
    for (i, r) in rows.iter().enumerate() {
        out.raw_set(i + 1, lua_table(lua, r).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    }
    Ok(Value::Table(out))
}

#[cfg(test)]
#[path = "code_values_tests.rs"]
mod tests;
