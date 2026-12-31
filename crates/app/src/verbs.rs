//! THE COMMANDS AS DATA. A command is written `space:verb { name = value, ... }` (docs/spec-luaml-commands.md; the reader is in luaml.rs).
//!
//! Every command is described ONCE, in verbs_table.rs: its names, what kind of value each one takes, which must be there, the choices, and
//! how the program says the same inside (the line of name value pairs that pairs.rs, doc.rs and project.rs read). From that one table come
//!   - the check of a written command: an unknown name, a wrong kind, a missing name are refused with the place (`to_lines`)
//!   - the line the program runs (`to_lines`)
//!   - the way back: a line of the log as a command (`command_of`), and with it the file that is written
//!   - the reference (`about`, `reference`).
//! There is no reader for a single command here. A new command is a new entry of the table.
//!
//! The log inside the program stays as it was: only what goes in and out is of the new form (verbs_files.rs).
use crate::luaml::{Command, Datum, Fault, Fields, Node, Place};
use crate::pairs::{is_number, tokens};
use crate::params::{self, Values};
use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
pub(crate) use crate::verbs_table::{COMMON, VERBS};

// ---------------------------------------------------------------- what a description is made of

/// what a value can be
pub(crate) enum Kind {
    Num,
    /// a whole number from 0
    Whole,
    /// true or false; inside a word that stands there or does not
    Yes,
    /// true or false; inside `on` or `off`
    OnOff,
    /// a text; inside in quotes only when it needs them
    Text,
    /// a text that stands in quotes inside always
    Quoted,
    /// the row a command acts on: its label in quotes, or the handle of a thing
    Row,
    /// a row too; inside in quotes only when it needs them, and "root" may be said
    RowName,
    /// a step in the history of a part: its number from 1, or the handle of the step
    Step,
    /// one row or several. `true`: inside every word is a row of its own (place, turn)
    Rows(bool),
    /// one of these words: as it is written, and as it is said inside
    Word(&'static [(&'static str, &'static str)]),
    /// a point or a direction: so many numbers. The text shows how it is written
    Point(usize, &'static str),
    /// a list of points, or of pairs of numbers
    Points(usize, &'static str),
    /// a list of whole numbers; inside one after the other
    Wholes,
    /// the same; inside with commas between them
    Commas,
    /// regions by their numbers: 3, or "1.2" for the piece that two outlines share
    Ids,
    /// regions by a point in each
    InRegions,
    /// words of the program's own, kept as they are
    Raw,
    Either(&'static [Kind]),
    /// a choice inside a value: a face, an outline
    Spelled(&'static [Spelling]),
    /// two of them, one behind the other
    Two(&'static Kind),
    /// one of it or a list of them; inside the name is said once for each
    Many(&'static Kind),
    /// a choice with names of its own: a word, or a table with the word first
    Choice(&'static [Variant]),
    /// the sides of an outline in their order: plain points (the word for them), and sides with names
    Path(&'static str, &'static [Variant]),
    /// a list of tables with these names (one alone may stand without the outer braces)
    Records(&'static [Name]),
    /// a list of them; inside one behind the other
    All(&'static Kind),
    /// a command as a value: {"fasteners:bolt", size = "M10"}
    Nested,
    /// a table without a kind whose words stand together behind its fixed word
    Behind(&'static Variant),
    /// a table with names of its own (the fields of a row in a table)
    Free,
}

/// how the inner line says a name
pub(crate) enum Old {
    /// this word, then the value
    As(&'static str),
    /// this word and these words behind it, then the value
    Lead(&'static str, &'static str),
    /// the word stands there when the value is true
    Flag(&'static str),
    /// the inner word of the choice is itself the flag ("" : nothing is said)
    Itself,
    /// every number of the point has a word of its own
    Spread(&'static [&'static str]),
    /// the same, and a word is left out when its number is 0
    Steps(&'static [&'static str]),
    /// the value stands where the head or the spelling has `$name`, or behind the fixed words of a variant
    Here,
    /// the kind says its words itself (a choice, a path, records)
    Own,
    /// this word and all that is left of the line
    Rest(&'static str),
    /// a line of its own before the command
    Before(&'static str),
    /// whose face it is: a part or a step by its handle. It says the step, and the part the command works on
    Owner,
    /// the label of what the command makes, where the inner line has no word for it: a line `rename` behind it
    Rename,
}

/// what a command makes: that can be bound to a handle
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Makes {
    Nothing,
    /// a part (or several), or a step when it changes one
    Part,
    /// a step of a part
    Step,
    Sketch,
    /// whatever row it makes: an assembly, an array, an instance, a copy, a mesh
    Row,
}

pub(crate) struct Name {
    pub name: &'static str,
    pub kind: Kind,
    pub old: Old,
    pub need: bool,
    pub about: &'static str,
    /// the program finds it itself when it is left out
    pub found: bool,
}

pub(crate) struct Variant {
    /// the first value of the table; "": a table without one
    pub kind: &'static str,
    /// words that are always said inside: the word of a group, and what follows it
    pub fixed: &'static [(&'static str, &'static str)],
    pub names: &'static [Name],
}

/// a choice inside a value: the ways it is said inside; the first one whose names are all there is taken
pub(crate) struct Spelling {
    pub kind: &'static str,
    pub forms: &'static [&'static str],
    pub names: &'static [Name],
}

pub(crate) struct Verb {
    pub space: &'static str,
    pub verb: &'static str,
    /// the first words of the inner line; `$name`: the value of that name stands there
    pub head: &'static str,
    /// flags that are always said inside
    pub flags: &'static [&'static str],
    pub names: &'static [Name],
    /// exactly one of each of these lists must be there
    pub one_of: &'static [&'static [&'static str]],
    /// names that say the same thing in other ways, none of which must be there
    pub other: &'static [&'static [&'static str]],
    /// the order of the words inside, where it is not that of the names
    pub order: &'static [&'static str],
    pub about: &'static str,
    pub example: &'static str,
    pub makes: Makes,
}

/// a word of the inner line with what follows it
type Group = (String, Vec<String>);

// ---------------------------------------------------------------- what a command can refer to

/// a thing behind a handle, as it is now
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Thing {
    /// the label of the row
    Row(String),
    /// the label of the part and the number of the step
    Step(String, usize),
    /// it was deleted
    Gone,
}

/// what stands behind the names in a command at this moment: the parameters, and the handles (small letters)
#[derive(Clone, Default)]
pub(crate) struct Env {
    pub values: Values,
    pub things: HashMap<String, Vec<Thing>>,
}

thread_local! {
    static ENV: RefCell<Env> = RefCell::default();
    // the command that is translated uses it: then the line inside does not say all, and the log keeps the command as well
    static USED: Cell<bool> = const { Cell::new(false) };
    // the part a face or a step belongs to
    static OWNER: RefCell<Option<(String, Place)>> = const { RefCell::new(None) };
    // a command of a script (code.rs): a step stands for its part where a row is asked for, and a text is never the name of a parameter
    static CODE: Cell<bool> = const { Cell::new(false) };
}

/// a parameter in the place of any value stands for its value
fn meant(n: &Node) -> Result<Cow<'_, Node>, Fault> {
    let Some(p) = params::named(n) else { return Ok(Cow::Borrowed(n)) };
    USED.set(true);
    ENV.with_borrow(|e| params::value_of(p, &e.values, n.at).map(|v| Cow::Owned(v.node(n.at))))
}

fn things(w: &str, at: Place) -> Result<Vec<Thing>, Fault> {
    USED.set(true);
    ENV.with_borrow(|e| match e.things.get(&w.to_lowercase()) {
        Some(v) if v.contains(&Thing::Gone) => no(at, format!("what {w} named is not there any more: it was deleted")),
        Some(v) => Ok(v.clone()),
        None => {
            let near = nearest(w, e.things.keys().map(String::as_str)).map(|n| format!("; is it {n}?")).unwrap_or_default();
            no(at, format!("there is no handle {w}{near}{} A handle is bound by the command that makes the thing: {w} = part:new {{ }}; the label of a row stands in quotes: \"{w}\"", if near.is_empty() { "." } else { "" }))
        }
    })
}

/// the labels a reference to rows means: a label in quotes, a handle (a list when it has several), {"item", of = handle, id = n}
fn labels(n: &Node) -> Option<Result<Vec<String>, Fault>> {
    let rows = |w: &str, at: Place| -> Result<Vec<String>, Fault> {
        things(w, at)?.into_iter().map(|t| match t {
            Thing::Row(l) => Ok(l),
            Thing::Step(l, _) if CODE.get() => Ok(l),
            Thing::Step(l, k) => no(at, format!("{w} is step {k} of {l}, and here must be a row")),
            Thing::Gone => no(at, "it was deleted"),
        }).collect()
    };
    match &n.is {
        Datum::Word(w) => Some(rows(w, n.at)),
        Datum::Table(t) if matches!(t.list.first().map(|x| &x.is), Some(Datum::Str(s)) if s.eq_ignore_ascii_case("item")) => Some((|| {
            let how = "one of several is written {\"item\", of = letters, id = 3}";
            let (Some(Node { is: Datum::Word(w), at }), Some(id)) = (named(t, "of"), named(t, "id")) else { return no(n.at, how) };
            if t.list.len() + t.named.len() != 3 {
                return no(n.at, how);
            }
            let all = rows(w, *at)?;
            let k: usize = whole_of(&Kind::Whole, id)?.parse().unwrap_or(0);
            all.get(k.wrapping_sub(1)).map(|l| vec![l.clone()]).ok_or(Fault { at: id.at, why: format!("{w} has {} things, and {k} is none of them (they count from 1)", all.len()) })
        })()),
        _ => None,
    }
}

fn owned(label: &str, at: Place) -> Result<(), Fault> {
    OWNER.with_borrow_mut(|o| match o {
        Some((l, _)) if l != label => no(at, format!("this belongs to {label}, and something else in the command to {l}: a command changes one part")),
        _ => {
            *o = Some((label.to_string(), at));
            Ok(())
        }
    })
}

/// `of = ...`: the part, and the step when it is one
fn owner_of(n: &Node) -> Result<Option<usize>, Fault> {
    USED.set(true);
    let (label, step) = match &n.is {
        Datum::Str(s) => (s.clone(), None),
        Datum::Word(w) => match &things(w, n.at)?[..] {
            [Thing::Row(l)] => (l.clone(), None),
            [Thing::Step(l, k)] => (l.clone(), Some(*k)),
            v => return no(n.at, format!("{w} stands for {} things, and here must be one", v.len())),
        },
        _ => return wrong(&Kind::Row, n),
    };
    owned(&label, n.at)?;
    Ok(step)
}

// ---------------------------------------------------------------- the words of a refusal

pub(crate) fn find(space: &str, verb: &str) -> Option<&'static Verb> {
    VERBS.iter().find(|v| v.space.eq_ignore_ascii_case(space) && v.verb.eq_ignore_ascii_case(verb))
}

/// how many letters must be changed to make b of a
fn far(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut last = row[0];
        row[0] = i + 1;
        for (j, y) in b.iter().enumerate() {
            let now = (last + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            last = std::mem::replace(&mut row[j + 1], now);
        }
    }
    row[b.len()]
}

/// the known word nearest to this one, when it is near enough to be meant
pub(crate) fn nearest<'a>(word: &str, known: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    let word = word.to_lowercase();
    known.map(|k| (if k.len() > 2 && word.len() > 2 && (k.starts_with(&word) || word.starts_with(k)) { 1 } else { far(&word, k) }, k)).min_by_key(|x| x.0).filter(|x| x.0 <= 1 + word.chars().count() / 4).map(|x| x.1)
}

fn list(names: impl Iterator<Item = String>) -> String {
    names.collect::<Vec<_>>().join(", ")
}

/// how a value of this kind is written
pub(crate) fn shown(k: &Kind) -> String {
    match k {
        Kind::Num => String::from("a number"),
        Kind::Whole => String::from("a whole number"),
        Kind::Yes | Kind::OnOff => String::from("true or false"),
        Kind::Text | Kind::Quoted => String::from("a text in quotes"),
        Kind::Row | Kind::RowName => String::from("the name of a row in quotes, or its handle"),
        Kind::Rows(_) => String::from("the name of a row in quotes, or its handle, or several: {\"A\", \"B\"}"),
        Kind::Step => String::from("the number of a step, or its handle"),
        Kind::Word(w) => w.iter().map(|w| format!("\"{}\"", w.0)).collect::<Vec<_>>().join(" | "),
        Kind::Point(_, s) => s.to_string(),
        Kind::Points(_, s) => format!("a list {{{s}, ...}}"),
        Kind::Wholes | Kind::Commas => String::from("a list of whole numbers {0, 4}"),
        Kind::Ids => String::from("a list of the numbers `sketch:regions {}` shows: {1, 3} or {\"1.2\"}"),
        Kind::InRegions => String::from("a list with a point in each region {{x, y}, ...}"),
        Kind::Raw => String::from("a text the program wrote"),
        Kind::Either(all) => all.iter().map(shown).collect::<Vec<_>>().join(", or "),
        Kind::Spelled(all) => all.iter().map(|s| table_shown(s.kind, s.names)).collect::<Vec<_>>().join(" | "),
        Kind::Two(k) => format!("two of them {{A, B}}, each one {}", shown(k)),
        Kind::Many(k) => format!("{}; or a list of them", shown(k)),
        Kind::Choice(all) => all.iter().map(|s| table_shown(s.kind, s.names)).collect::<Vec<_>>().join(" | "),
        Kind::Path(_, all) => format!("a list of points {{x, y}} and sides {}", all.iter().map(|s| table_shown(s.kind, s.names)).collect::<Vec<_>>().join(" | ")),
        Kind::Records(n) => format!("a list of {}", table_shown("", n)),
        Kind::All(k) => format!("a list of {}", shown(k)),
        Kind::Nested => String::from("a command as a table: {\"fasteners:bolt\", size = \"M10\"}"),
        Kind::Behind(v) => table_shown("", v.names),
        Kind::Free => String::from("a table {name = value, ...}"),
    }
}

fn table_shown(kind: &str, names: &[Name]) -> String {
    if names.is_empty() {
        return format!("\"{kind}\"");
    }
    let first = (!kind.is_empty()).then(|| format!("\"{kind}\""));
    format!("{{{}}}", first.into_iter().chain(names.iter().map(|n| format!("{}{} = {}", n.name, if n.need { "" } else { "?" }, short(&n.kind)))).collect::<Vec<_>>().join(", "))
}

// the same in few letters, inside a table
fn short(k: &Kind) -> String {
    match k {
        Kind::Num => String::from("N"),
        Kind::Whole | Kind::Step => String::from("n"),
        Kind::Row => String::from("ROW"),
        Kind::Points(_, s) => format!("{{{s}, ...}}"),
        k => shown(k),
    }
}

fn what(n: &Node) -> String {
    match &n.is {
        Datum::Num(x) => format!("the number {x}"),
        Datum::Str(s) => format!("the text \"{}\"", s.chars().take(40).collect::<String>()),
        Datum::Bool(b) => b.to_string(),
        Datum::Word(w) => format!("{w} without quotes (a handle)"),
        Datum::Param(p) => format!("the parameter {p}"),
        Datum::Table(t) if t.list.is_empty() && t.named.is_empty() => String::from("an empty table"),
        Datum::Table(_) => format!("the table {}", n.to_string().chars().take(60).collect::<String>()),
    }
}

fn no<T>(at: Place, why: impl Into<String>) -> Result<T, Fault> {
    Err(Fault { at, why: why.into() })
}

fn wrong<T>(k: &Kind, n: &Node) -> Result<T, Fault> {
    no(n.at, format!("here stands {}, and it must be {}", what(n), shown(k)))
}

// ---------------------------------------------------------------- a value as inner words

/// a text as the inner line holds it. `known`: the words of the command, which must not be taken for its names
fn quoted(n: &Node, s: &str, always: bool, known: &[&str]) -> Result<String, Fault> {
    if s.trim().is_empty() {
        return no(n.at, "an empty text is no name");
    }
    if s.contains(['"', '\n', '\r']) {
        return no(n.at, "a name cannot have a double quote or the end of a line in it");
    }
    let bare = !always && !s.contains(|c: char| c.is_whitespace() || matches!(c, '=' | ';')) && !known.contains(&s);
    Ok(if bare { s.to_string() } else { format!("\"{s}\"") })
}

fn text_of(k: &Kind, n: &Node) -> Result<String, Fault> {
    if matches!(k, Kind::Row | Kind::Rows(_) | Kind::RowName) {
        if let Some(l) = labels(n) {
            return match &l?[..] {
                [one] => Ok(one.clone()),
                v => no(n.at, format!("this stands for {} rows, and here must be one", v.len())),
            };
        }
    }
    match &n.is {
        Datum::Word(w) => no(n.at, format!("{w} stands here without quotes: a text goes in quotes: \"{w}\"")),
        Datum::Str(s) => Ok(s.clone()),
        _ => wrong(k, n),
    }
}

fn num_of(n: &Node) -> Result<String, Fault> {
    match &n.is {
        Datum::Num(x) => Ok(x.clone()),
        // the name of a parameter, or a formula
        Datum::Str(_) | Datum::Param(_) | Datum::Word(_) => {
            USED.set(true);
            ENV.with_borrow(|e| params::number(n, &e.values)).map(|v| format!("{v}"))
        }
        Datum::Table(t) if matches!(t.list.first().map(|x| &x.is), Some(Datum::Str(_))) => {
            USED.set(true);
            ENV.with_borrow(|e| params::number(n, &e.values)).map(|v| format!("{v}"))
        }
        _ => wrong(&Kind::Num, n),
    }
}

fn whole_of(k: &Kind, n: &Node) -> Result<String, Fault> {
    let x = num_of(n)?;
    match x.parse::<usize>() {
        Ok(_) => Ok(x),
        _ if !matches!(n.is, Datum::Num(_)) => no(n.at, format!("this is {x}, and it must be a whole number ({{\"round\", ...}} makes one)")),
        _ => wrong(k, n),
    }
}

// the values of a list; one thing alone counts as a list of one when `alone`
fn items<'a>(k: &Kind, n: &'a Node, alone: bool) -> Result<Vec<&'a Node>, Fault> {
    match &n.is {
        Datum::Table(t) if t.named.is_empty() && !t.list.is_empty() => Ok(t.list.iter().collect()),
        Datum::Table(_) => wrong(k, n),
        _ if alone => Ok(vec![n]),
        _ => wrong(k, n),
    }
}

fn numbers(k: &Kind, n: &Node, many: usize) -> Result<Vec<String>, Fault> {
    let v = items(k, n, false)?;
    if v.len() != many {
        return wrong(k, n);
    }
    v.into_iter().map(num_of).collect()
}

/// the inner words of a value
fn put(k: &Kind, n: &Node, known: &[&str]) -> Result<Vec<String>, Fault> {
    let one = |s: String| Ok(vec![s]);
    let n = &*meant(n)?;
    match k {
        Kind::RowName => one(quoted(n, &text_of(k, n)?, false, known)?),
        Kind::Step => match &n.is {
            Datum::Word(w) => match &things(w, n.at)?[..] {
                [Thing::Step(l, i)] => {
                    owned(l, n.at)?;
                    one(i.to_string())
                }
                _ => no(n.at, format!("{w} is no step: a step is bound by the command that makes it: {w} = body:fillet {{ ... }}")),
            },
            _ => one(whole_of(k, n)?),
        },
        Kind::Num => one(num_of(n)?),
        Kind::Whole => one(whole_of(k, n)?),
        Kind::Yes => match n.is {
            Datum::Bool(true) => Ok(vec![]),
            _ => wrong(k, n),
        },
        Kind::OnOff => match n.is {
            Datum::Bool(b) => one(String::from(if b { "on" } else { "off" })),
            _ => wrong(k, n),
        },
        Kind::Text => one(quoted(n, &text_of(k, n)?, false, known)?),
        Kind::Quoted | Kind::Row => one(quoted(n, &text_of(k, n)?, true, known)?),
        Kind::Rows(_) => {
            let v = match &n.is {
                Datum::Table(t) if t.named.is_empty() && labels(n).is_none() => items(k, n, false)?,
                _ => vec![n],
            };
            let mut out = vec![];
            for n in v {
                match labels(n) {
                    Some(l) => out.extend(l?.iter().map(|l| quoted(n, l, true, known)).collect::<Result<Vec<_>, _>>()?),
                    None => out.push(quoted(n, &text_of(k, n)?, true, known)?),
                }
            }
            Ok(out)
        }
        Kind::Word(words) => {
            let Datum::Str(s) = &n.is else { return wrong(k, n) };
            match words.iter().find(|w| w.0.eq_ignore_ascii_case(s)) {
                Some(w) => Ok(w.1.split_whitespace().map(String::from).collect()),
                None => {
                    let near = nearest(s, words.iter().map(|w| w.0)).map(|w| format!(" (\"{w}\"?)")).unwrap_or_default();
                    no(n.at, format!("\"{s}\" is not one of {}{near}", list(words.iter().map(|w| format!("\"{}\"", w.0)))))
                }
            }
        }
        Kind::Point(many, _) => numbers(k, n, *many),
        Kind::Points(many, _) => {
            let v = items(k, n, false)?;
            // (one point alone: the braces of the list are missing)
            if v.iter().all(|x| !matches!(x.is, Datum::Table(_))) {
                return wrong(k, n);
            }
            Ok(v.into_iter().map(|p| numbers(&Kind::Point(*many, if *many == 2 { "two numbers {a, b}" } else { "three numbers {a, b, c}" }), p, *many)).collect::<Result<Vec<_>, _>>()?.concat())
        }
        Kind::Wholes => items(k, n, true)?.into_iter().map(|x| whole_of(k, x)).collect(),
        Kind::Commas => one(items(k, n, true)?.into_iter().map(|x| whole_of(k, x)).collect::<Result<Vec<_>, _>>()?.join(",")),
        Kind::Ids => {
            let id = |x: &Node| match &x.is {
                Datum::Str(s) if s.split('.').all(|p| p.parse::<usize>().is_ok()) => Ok(s.clone()),
                Datum::Num(s) if s.contains('.') => no(x.at, format!("the number of a shared region stands in quotes: \"{s}\"")),
                Datum::Str(_) => wrong(k, x),
                _ => whole_of(k, x),
            };
            one(items(k, n, true)?.into_iter().map(id).collect::<Result<Vec<_>, _>>()?.join(","))
        }
        Kind::InRegions => {
            let v = items(k, n, false)?;
            if v.iter().all(|x| !matches!(x.is, Datum::Table(_))) {
                return wrong(k, n);
            }
            let mut out = vec![];
            for p in v {
                out.push(String::from("at"));
                out.extend(numbers(&Kind::Point(2, "a point {x, y}"), p, 2)?);
            }
            Ok(out)
        }
        Kind::Raw => match &n.is {
            Datum::Str(s) if !s.contains(['\n', '\r']) && !s.trim().is_empty() => one(s.trim().to_string()),
            Datum::Num(s) => one(s.clone()),
            Datum::Bool(b) => one(String::from(if *b { "on" } else { "off" })),
            _ => wrong(k, n),
        },
        Kind::Either(all) => {
            let mut told = None;
            for x in *all {
                match put(x, n, known) {
                    Ok(v) => return Ok(v),
                    // (the fault that lies deepest in the value is the one to tell)
                    Err(f) if f.at != n.at => told = Some(f),
                    Err(_) => {}
                }
            }
            told.map_or_else(|| wrong(k, n), Err)
        }
        Kind::Spelled(all) => {
            let (kind, t) = kind_of(k, n, all.iter().map(|s| s.kind))?;
            let s = &all[kind];
            check_names(s.names, t, n.at, &format!("\"{}\"", s.kind), &[])?;
            let mut said = vec![];
            for x in s.names {
                match (named(t, x.name), &x.old) {
                    (Some(v), Old::Owner) => {
                        if let Some(step) = owner_of(v)?.filter(|_| named(t, "step").is_none()) {
                            said.push(("step", vec![step.to_string()]));
                        }
                    }
                    (Some(v), _) => said.push((x.name, put(&x.kind, v, known)?)),
                    _ => {}
                }
            }
            for form in s.forms {
                let words: Vec<&str> = form.split_whitespace().collect();
                if words.iter().filter_map(|w| w.strip_prefix('$')).all(|w| said.iter().any(|s| s.0 == w)) && said.iter().all(|s| words.contains(&format!("${}", s.0).as_str())) {
                    return Ok(words.iter().flat_map(|w| match w.strip_prefix('$') {
                        Some(x) => said.iter().find(|s| s.0 == x).map(|s| s.1.clone()).unwrap_or_default(),
                        None => vec![w.to_string()],
                    }).collect());
                }
            }
            wrong(k, n)
        }
        Kind::Two(of) => {
            let v = items(k, n, false)?;
            if v.len() != 2 {
                return wrong(k, n);
            }
            Ok([put(of, v[0], known)?, put(of, v[1], known)?].concat())
        }
        Kind::All(of) => Ok(items(k, n, true)?.into_iter().map(|x| put(of, x, known)).collect::<Result<Vec<_>, _>>()?.concat()),
        Kind::Nested => {
            let Datum::Table(t) = &n.is else { return wrong(k, n) };
            let Some((space, verb)) = t.list.first().and_then(|x| if let Datum::Str(s) = &x.is { s.split_once(':') } else { None }) else { return wrong(k, n) };
            let c = Command { at: n.at, space: space.to_string(), verb: verb.to_string(), fields: Fields { list: t.list[1..].to_vec(), named: t.named.clone() }, binds: vec![] };
            let v = entry(&c)?;
            let owner = OWNER.take();
            let lines = checked(v, &c)?;
            OWNER.set(owner);
            Ok(tokens(lines.last().map_or("", |l| l)))
        }
        Kind::Free => {
            let Datum::Table(t) = &n.is else { return wrong(k, n) };
            if !t.list.is_empty() || t.named.is_empty() {
                return wrong(k, n);
            }
            let mut out = vec![];
            for (name, _, x) in &t.named {
                out.push(name.clone());
                out.push(match &x.is {
                    Datum::Str(s) => quoted(x, s, false, known)?,
                    _ => put(&Kind::Raw, x, known)?.concat(),
                });
            }
            Ok(out)
        }
        Kind::Many(_) | Kind::Choice(_) | Kind::Path(..) | Kind::Records(_) | Kind::Behind(_) => wrong(k, n),
    }
}

/// the names of a table that is given
fn named<'a>(t: &'a Fields, name: &str) -> Option<&'a Node> {
    t.named.iter().find(|x| x.0.eq_ignore_ascii_case(name)).map(|x| &x.2)
}

const EMPTY: &Fields = &Fields { list: vec![], named: vec![] };

/// which choice a value is, and its table: a word alone, or a table with the word first
fn kind_of<'a>(k: &Kind, n: &'a Node, kinds: impl Iterator<Item = &'static str> + Clone) -> Result<(usize, &'a Fields), Fault> {
    let (word, at, t) = match &n.is {
        Datum::Str(s) => (s.as_str(), n.at, EMPTY),
        Datum::Table(t) => match t.list.first() {
            None => ("", n.at, t),
            Some(Node { is: Datum::Str(s), at }) if !s.is_empty() => (s.as_str(), *at, t),
            _ => return wrong(k, n),
        },
        _ => return wrong(k, n),
    };
    match kinds.clone().position(|x| x.eq_ignore_ascii_case(word)) {
        Some(i) if t.list.len() < 2 => Ok((i, t)),
        Some(_) => no(t.list[1].at, format!("behind \"{word}\" every value has its name")),
        None if word.is_empty() => no(n.at, format!("the kind is missing: the first value of the table is one of {}", list(kinds.filter(|k| !k.is_empty()).map(|k| format!("\"{k}\""))))),
        None => {
            let near = nearest(word, kinds.clone()).filter(|k| !k.is_empty()).map(|w| format!(" (\"{w}\"?)")).unwrap_or_default();
            no(at, format!("\"{word}\" is not one of {}{near}", list(kinds.filter(|k| !k.is_empty()).map(|k| format!("\"{k}\"")))))
        }
    }
}

// the word a name had in the old form
fn old_word(n: &Name) -> Option<&'static str> {
    match n.old {
        Old::As(w) | Old::Flag(w) | Old::Lead(w, _) | Old::Rest(w) => Some(w),
        _ => None,
    }
}

fn check_names(names: &[Name], t: &Fields, at: Place, whose: &str, more: &[Name]) -> Result<(), Fault> {
    let all = || names.iter().chain(more);
    if let Some((k, at, _)) = t.named.iter().find(|x| !all().any(|n| n.name.eq_ignore_ascii_case(&x.0))) {
        let hint = all().find(|n| old_word(n) == Some(k.to_lowercase().as_str())).map(|n| format!("; it is called {} here", n.name)).or_else(|| nearest(k, all().map(|n| n.name)).map(|n| format!("; is it {n}?"))).unwrap_or_default();
        let known = if names.is_empty() { String::from("; it has no names") } else { format!("{} Names of {whose}: {}", if hint.ends_with('?') { "" } else { "." }, list(names.iter().map(|n| n.name.to_string()))) };
        return no(*at, format!("{k} is not a name of {whose}{hint}{known}"));
    }
    if let Some(n) = names.iter().find(|n| n.need && named(t, n.name).is_none()) {
        return no(at, format!("{} is missing in {whose}: {} ({})", n.name, n.about, shown(&n.kind)));
    }
    Ok(())
}

/// the words a name says inside
fn groups_of(x: &Name, n: &Node, known: &[&str], out: &mut Vec<Group>, before: &mut Vec<String>) -> Result<(), Fault> {
    let n = &*meant(n)?;
    if let (Old::Rename, Kind::Many(of)) = (&x.old, &x.kind) {
        let v = match &n.is {
            Datum::Table(_) => items(&x.kind, n, false)?,
            _ => vec![n],
        };
        return v.into_iter().try_for_each(|n| put(of, n, known).map(|_| ()));
    }
    if let Kind::Many(of) = &x.kind {
        // one alone, else a list of them; the fault of the more fitting way is told
        let mut alone = vec![];
        let inner = |n: &Node, out: &mut Vec<Group>| -> Result<(), Fault> { put(of, n, known).map(|v| out.push((old_word(x).unwrap_or("").to_string(), v))) };
        let first = inner(n, &mut alone);
        if first.is_ok() {
            out.extend(alone);
            return Ok(());
        }
        let nested = match &n.is {
            Datum::Table(t) => t.named.is_empty() && !t.list.is_empty() && (matches!(t.list[0].is, Datum::Table(_)) || !matches!(**of, Kind::Point(..) | Kind::Wholes)) && (!matches!(**of, Kind::Two(_)) || matches!(&t.list[0].is, Datum::Table(f) if f.list.len() == 2)),
            _ => false,
        };
        if !nested {
            return first;
        }
        for v in items(&x.kind, n, false)? {
            inner(v, out)?;
        }
        return Ok(());
    }
    match (&x.old, &x.kind) {
        (_, Kind::Choice(all)) => {
            let (i, t) = kind_of(&x.kind, n, all.iter().map(|v| v.kind))?;
            let v = &all[i];
            let whose = if v.kind.is_empty() { x.name.to_string() } else { format!("\"{}\"", v.kind) };
            check_names(v.names, t, n.at, &whose, &[])?;
            for (w, more) in v.fixed {
                out.push((w.to_string(), more.split_whitespace().map(String::from).collect()));
            }
            let faced = v.names.iter().any(|y| matches!(y.old, Old::Owner));
            for y in v.names {
                let Some(value) = named(t, y.name) else {
                    // a face without its step: that of `of`, else the first
                    if faced && y.name == "step" {
                        let step = named(t, "of").map(owner_of).transpose()?.flatten().unwrap_or(1);
                        out.push((old_word(y).unwrap_or("").to_string(), vec![step.to_string()]));
                    }
                    continue;
                };
                match y.old {
                    Old::Owner => {
                        owner_of(value)?;
                    }
                    Old::Here => {
                        let words = put(&y.kind, value, known)?;
                        if let Some(g) = out.last_mut() {
                            g.1.extend(words);
                        }
                    }
                    _ => groups_of(y, value, known, out, before)?,
                }
            }
            Ok(())
        }
        (_, Kind::Behind(v)) => {
            let Datum::Table(t) = &n.is else { return wrong(&x.kind, n) };
            if let Some(v) = t.list.first() {
                return no(v.at, "every value has its name here");
            }
            check_names(v.names, t, n.at, x.name, &[])?;
            for (w, more) in v.fixed {
                out.push((w.to_string(), more.split_whitespace().map(String::from).collect()));
            }
            for y in v.names {
                if let Some(value) = named(t, y.name) {
                    groups_of(y, value, known, out, before)?;
                }
            }
            Ok(())
        }
        (_, Kind::Path(plain, all)) => {
            for side in items(&x.kind, n, false)? {
                match &side.is {
                    Datum::Table(t) if matches!(t.list.first().map(|x| &x.is), Some(Datum::Str(_))) => {
                        let (i, t) = kind_of(&x.kind, side, all.iter().map(|v| v.kind))?;
                        check_names(all[i].names, t, side.at, &format!("\"{}\"", all[i].kind), &[])?;
                        for y in all[i].names {
                            if let Some(value) = named(t, y.name) {
                                groups_of(y, value, known, out, before)?;
                            }
                        }
                    }
                    _ => {
                        let p = numbers(&Kind::Point(2, "a point {x, y}, or a side {\"arc\", to = {x, y}, ...}"), side, 2)?;
                        match out.last_mut().filter(|g| g.0 == *plain) {
                            Some(g) => g.1.extend(p),
                            None => out.push((plain.to_string(), p)),
                        }
                    }
                }
            }
            Ok(())
        }
        (_, Kind::Records(names)) => {
            let v = match &n.is {
                Datum::Table(t) if !t.named.is_empty() => vec![n],
                _ => items(&x.kind, n, false)?,
            };
            for r in v {
                let Datum::Table(t) = &r.is else { return wrong(&x.kind, r) };
                if let Some(v) = t.list.first() {
                    return no(v.at, format!("every value has its name here: {}", table_shown("", names)));
                }
                check_names(names, t, r.at, x.name, &[])?;
                for y in *names {
                    if let Some(value) = named(t, y.name) {
                        groups_of(y, value, known, out, before)?;
                    }
                }
            }
            Ok(())
        }
        (Old::As(w), _) => put(&x.kind, n, known).map(|v| out.push((w.to_string(), v))),
        (Old::Lead(w, lead), _) => put(&x.kind, n, known).map(|v| out.push((w.to_string(), lead.split_whitespace().map(String::from).chain(v).collect()))),
        (Old::Flag(w), _) => match n.is {
            Datum::Bool(false) => Ok(()),
            _ => put(&x.kind, n, known).map(|v| out.push((w.to_string(), v))),
        },
        (Old::Rest(w), _) => put(&x.kind, n, known).map(|v| out.push((w.to_string(), v))),
        (Old::Itself, _) => put(&x.kind, n, known).map(|v| out.extend(v.first().map(|w| (w.clone(), v[1..].to_vec())))),
        (Old::Spread(words), _) => put(&x.kind, n, known).map(|v| out.extend(words.iter().zip(v).map(|(w, v)| (w.to_string(), vec![v])))),
        (Old::Steps(words), _) => put(&x.kind, n, known).map(|v| {
            // (a way of nothing at all is said whole: the command itself refuses it)
            let none = v.iter().all(|v| v.parse() == Ok(0.0));
            out.extend(words.iter().zip(v).filter(|(_, v)| none || v.parse() != Ok(0.0)).map(|(w, v)| (w.to_string(), vec![v])));
        }),
        (Old::Before(line), _) => put(&x.kind, n, known).map(|v| before.push(format!("{line} {}", v.join(" ")))),
        (Old::Here | Old::Own | Old::Owner | Old::Rename, _) => put(&x.kind, n, known).map(|_| ()),
    }
}

fn add_words(names: &'static [Name], out: &mut Vec<&'static str>) {
    for n in names {
        match (&n.old, &n.kind) {
            (Old::Spread(w) | Old::Steps(w), _) => out.extend(w.iter()),
            (Old::Itself, Kind::Word(w)) => out.extend(w.iter().filter_map(|w| w.1.split_whitespace().next())),
            _ => out.extend(old_word(n)),
        }
        match &n.kind {
            Kind::Choice(all) => all.iter().for_each(|v| {
                out.extend(v.fixed.iter().map(|f| f.0));
                add_words(v.names, out);
            }),
            Kind::Path(plain, all) => {
                out.push(plain);
                all.iter().for_each(|v| add_words(v.names, out));
            }
            Kind::Records(names) => add_words(names, out),
            Kind::Behind(v) => {
                out.extend(v.fixed.iter().map(|f| f.0));
                add_words(v.names, out);
            }
            _ => {}
        }
    }
}

/// every word of the inner line that begins a group: the names of the command as the program knows them
pub(crate) fn words_of(v: &Verb) -> Vec<&'static str> {
    let mut out: Vec<&'static str> = v.flags.to_vec();
    add_words(v.names, &mut out);
    add_words(COMMON, &mut out);
    out
}

/// the entry of a command, or why there is none
pub(crate) fn entry(c: &Command) -> Result<&'static Verb, Fault> {
    if let Some(v) = find(&c.space, &c.verb) {
        return Ok(v);
    }
    let said = format!("{}:{}", c.space, c.verb);
    let line = |v: &Verb| format!("{}:{}", v.space, v.verb);
    let same: Vec<String> = VERBS.iter().filter(|v| v.verb.eq_ignore_ascii_case(&c.verb)).map(line).collect();
    let here: Vec<&Verb> = VERBS.iter().filter(|v| v.space.eq_ignore_ascii_case(&c.space)).collect();
    let why = match (here.is_empty(), same.is_empty()) {
        (_, false) => format!("; is it {}?", same.join(" or ")),
        (false, _) => {
            let near = nearest(&c.verb, here.iter().map(|v| v.verb)).map(|w| format!("; is it {}:{w}?", here[0].space)).unwrap_or_default();
            format!("{near} In the space {}: {}", here[0].space, list(here.iter().map(|v| v.verb.to_string())))
        }
        _ => {
            let all: Vec<String> = VERBS.iter().map(line).collect();
            nearest(&said, all.iter().map(String::as_str)).map(|w| format!("; is it {w}?")).unwrap_or_else(|| format!(". The spaces: {}", spaces().join(", ")))
        }
    };
    no(c.at, format!("there is no command {said}{why}"))
}

pub(crate) fn spaces() -> Vec<&'static str> {
    let mut out: Vec<&'static str> = vec![];
    VERBS.iter().for_each(|v| if !out.contains(&v.space) { out.push(v.space) });
    out
}

/// a command as the lines the program runs: checked whole, nothing is run here. (More than one line when a name says what must be
/// active first.) A refusal says the command, the place and what is right
pub(crate) fn to_lines(c: &Command) -> Result<Vec<String>, Fault> {
    translate(c, &Env::default()).map(|d| d.lines)
}

/// a command translated
pub(crate) struct Done {
    /// the inner lines; the last one is the command itself, those before it make something active
    pub lines: Vec<String>,
    /// the labels of what is made, when they are given afterwards: one for all, or one for each
    pub rename: Vec<String>,
    /// the lines do not say all that the command says (a parameter, a handle, a name of its own)
    pub more: bool,
}

/// `to_lines` with what the names in it stand for now
pub(crate) fn translate(c: &Command, env: &Env) -> Result<Done, Fault> {
    let v = entry(c)?;
    let was = ENV.replace(env.clone());
    USED.set(false);
    let done = checked(v, c);
    let rename = v.names.iter().find(|n| matches!(n.old, Old::Rename)).and_then(|n| named(&c.fields, n.name)).and_then(|n| meant(n).ok()).map_or(vec![], |n| match &n.is {
        Datum::Str(s) => vec![s.trim().to_string()],
        Datum::Table(t) => t.list.iter().filter_map(|x| if let Datum::Str(s) = &x.is { Some(s.trim().to_string()) } else { None }).collect(),
        _ => vec![],
    });
    ENV.set(was);
    let lines = done.map_err(|f| Fault { at: f.at, why: format!("{}:{}: {}. Example: {}", v.space, v.verb, f.why, v.example) })?;
    if let (Some(at), true) = (c.binds.first().map(|b| b.1), v.makes == Makes::Nothing) {
        return no(at, format!("{}:{} makes nothing that could be called {}", v.space, v.verb, c.binds[0].0));
    }
    Ok(Done { more: USED.get() || v.names.iter().any(|n| n.found) || !rename.is_empty() || lines.len() > 1 || !c.binds.is_empty(), rename, lines })
}

/// the same for a command of a script
pub(crate) fn translate_code(c: &Command, env: &Env) -> Result<Done, Fault> {
    CODE.set(true);
    let done = translate(c, env);
    CODE.set(false);
    done
}

pub(crate) fn in_code() -> bool {
    CODE.get()
}

fn checked(v: &'static Verb, c: &Command) -> Result<Vec<String>, Fault> {
    let whose = format!("{}:{}", v.space, v.verb);
    let t = &c.fields;
    if let Some(n) = t.list.first() {
        return no(n.at, format!("{} stands without a name: every value has its name", what(n)));
    }
    check_names(v.names, t, c.at, &whose, COMMON)?;
    for set in v.one_of {
        match set.iter().filter(|n| named(t, n).is_some()).count() {
            1 => {}
            0 => return no(c.at, format!("one of {} is missing", set.join(", "))),
            _ => return no(c.at, format!("only one of {} can be given", set.join(", "))),
        }
    }
    for (name, others) in unless(v) {
        if let (None, Some(x), false) = (named(t, name), v.names.iter().find(|x| x.name == name), others.iter().any(|o| named(t, o).is_some())) {
            return no(c.at, format!("{name} is missing in {whose}: {} ({}); or one of {}", x.about, shown(&x.kind), others.join(", ")));
        }
    }
    let known = words_of(v);
    let (mut groups, mut before): (Vec<Group>, Vec<String>) = (vec![], vec![]);
    let mut head = vec![];
    OWNER.set(None);
    for w in v.head.split_whitespace() {
        match w.strip_prefix('$') {
            None => head.push(w.to_string()),
            Some(name) => {
                if let (Some(x), Some(n)) = (v.names.iter().find(|x| x.name == name), named(t, name)) {
                    head.extend(put(&x.kind, n, &known)?);
                }
            }
        }
    }
    for x in v.names.iter().chain(COMMON) {
        if let Some(n) = named(t, x.name) {
            groups_of(x, n, &known, &mut groups, &mut before)?;
        }
    }
    groups.extend(v.flags.iter().map(|f| (f.to_string(), vec![])));
    if !v.order.is_empty() {
        groups.sort_by_key(|g| v.order.iter().position(|o| *o == g.0).unwrap_or(v.order.len()));
    }
    for (w, more) in groups {
        head.push(w);
        head.extend(more);
    }
    // a face or a step says which part is meant
    if let (Some((label, at)), Some(x)) = (OWNER.take(), v.names.iter().find(|x| x.name == "row")) {
        if let Old::Before(line) = x.old {
            match named(t, "row") {
                None => before.push(format!("{line} \"{label}\"")),
                Some(_) if before.iter().any(|b| *b == format!("{line} \"{label}\"")) => {}
                Some(n) => return no(at, format!("this belongs to {label}, and the command changes {}", what(n))),
            }
        }
    }
    before.push(head.join(" "));
    Ok(before)
}

// ---------------------------------------------------------------- the way back: inner words as a value

/// a number as this form writes it
fn number(s: &str) -> Option<Node> {
    if !is_number(s) {
        return None;
    }
    let s = s.replace(',', ".");
    let s = s.strip_prefix('+').unwrap_or(&s);
    s.chars().all(|c| c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | 'e' | 'E')).then(|| Node::num(s))
}

fn whole(s: &str) -> Option<Node> {
    s.parse::<usize>().ok().filter(|_| !s.starts_with('+')).map(|_| Node::num(s))
}

fn unquoted(w: &[String]) -> Option<Node> {
    let s = w.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" ");
    (!s.trim().is_empty()).then(|| Node::text(s))
}

fn point(w: &[String]) -> Option<Node> {
    Some(Node::list(w.iter().map(|x| number(x)).collect::<Option<Vec<_>>>()?))
}

fn tagged(kind: &str, named: Vec<(&'static str, Node)>) -> Node {
    if named.is_empty() {
        return Node::text(kind);
    }
    let list = if kind.is_empty() { vec![] } else { vec![Node::text(kind)] };
    Node::new(Datum::Table(Fields { list, named: named.into_iter().map(|(k, n)| (k.to_string(), Place::default(), n)).collect() }))
}

/// how many words a value of this kind has inside
fn width(k: &Kind) -> usize {
    match k {
        Kind::Point(n, _) => *n,
        _ => 1,
    }
}

/// the ways the front of these words can be a value of this kind: the value and how many words it took
fn fronts(k: &Kind, w: &[String]) -> Vec<(Node, usize)> {
    match k {
        Kind::Spelled(all) => {
            let mut out = vec![];
            for s in *all {
                for form in s.forms {
                    let (mut i, mut got, mut fits) = (0, vec![], true);
                    for p in form.split_whitespace() {
                        let y = p.strip_prefix('$').and_then(|n| s.names.iter().find(|y| y.name == n));
                        let wide = y.map_or(1, |y| width(&y.kind));
                        let Some(x) = w.get(i..i + wide) else {
                            fits = false;
                            break;
                        };
                        match y {
                            None => fits = x[0] == p,
                            // (a row stands in quotes there: else it is the next word)
                            Some(y) if matches!(y.kind, Kind::Row) && !x[0].starts_with('"') => fits = false,
                            Some(y) => match get(&y.kind, x) {
                                Some(v) => got.push((y.name, v)),
                                None => fits = false,
                            },
                        }
                        if !fits {
                            break;
                        }
                        i += wide;
                    }
                    if fits {
                        out.push((tagged(s.kind, got), i));
                    }
                }
            }
            out
        }
        k => (1..=w.len()).filter_map(|n| get(k, &w[..n]).map(|v| (v, n))).collect(),
    }
}

/// the value that all of these words say; None: they are none of this kind
fn get(k: &Kind, w: &[String]) -> Option<Node> {
    let one = || if let [x] = w { Some(x.as_str()) } else { None };
    match k {
        Kind::Num => number(one()?),
        Kind::Whole | Kind::Step => whole(one()?),
        Kind::Yes => w.is_empty().then(|| Node::new(Datum::Bool(true))),
        Kind::OnOff if w.is_empty() => Some(Node::new(Datum::Bool(true))),
        Kind::OnOff => match one()? {
            "on" => Some(Node::new(Datum::Bool(true))),
            "off" => Some(Node::new(Datum::Bool(false))),
            _ => None,
        },
        Kind::Text | Kind::Quoted | Kind::Row | Kind::RowName => unquoted(w),
        Kind::Rows(each) => match w.len() > 1 && (*each || w.iter().any(|x| x.starts_with('"'))) {
            true => Some(Node::list(w.iter().map(|x| unquoted(std::slice::from_ref(x))).collect::<Option<Vec<_>>>()?)),
            false => unquoted(w),
        },
        Kind::Word(all) => {
            let said = w.join(" ");
            let said = said.trim_matches('"');
            all.iter().find(|x| x.1 == said).map(|x| Node::text(x.0))
        }
        Kind::Point(many, _) => (w.len() == *many).then(|| point(w))?,
        Kind::Points(many, _) => {
            let w: Vec<String> = w.iter().map(|x| x.trim_end_matches(',').to_string()).collect();
            (!w.is_empty() && w.len() % many == 0).then(|| w.chunks(*many).map(point).collect::<Option<Vec<_>>>().map(Node::list))?
        }
        Kind::Wholes => (!w.is_empty()).then(|| w.iter().flat_map(|x| x.split(',')).map(whole).collect::<Option<Vec<_>>>().map(Node::list))?,
        Kind::Commas => {
            let mut v = vec![];
            for x in w.iter().flat_map(|x| x.split(',')).filter(|x| !x.is_empty()) {
                match x.split_once('-') {
                    Some((a, b)) => v.extend((a.parse::<usize>().ok()?..=b.parse::<usize>().ok().filter(|b| *b < 100_000)?).map(|n| Node::num(n.to_string()))),
                    None => v.push(whole(x)?),
                }
            }
            (!v.is_empty()).then(|| Node::list(v))
        }
        Kind::Ids => {
            let v: Vec<&str> = w.iter().flat_map(|x| x.split(',')).filter(|x| !x.is_empty()).collect();
            let fits = !v.is_empty() && v.iter().all(|x| x.split('.').all(|p| p.parse::<usize>().is_ok()));
            fits.then(|| Node::list(v.iter().map(|x| if x.contains('.') { Node::text(*x) } else { Node::num(*x) }).collect()))
        }
        Kind::InRegions => (!w.is_empty() && w.len() % 3 == 0 && w.chunks(3).all(|c| c[0] == "at")).then(|| w.chunks(3).map(|c| point(&c[1..])).collect::<Option<Vec<_>>>().map(Node::list))?,
        Kind::Raw => match w {
            [] => None,
            [x] if number(x).is_some_and(|n| n.to_string() == *x) => number(x),
            w => Some(Node::text(w.join(" "))),
        },
        Kind::Either(all) => all.iter().find_map(|k| get(k, w)),
        Kind::Spelled(_) => fronts(k, w).into_iter().find(|x| x.1 == w.len()).map(|x| x.0),
        Kind::Two(of) => fronts(of, w).into_iter().find_map(|(a, n)| get(of, &w[n..]).map(|b| Node::list(vec![a, b]))),
        Kind::All(of) => {
            fn rest(of: &Kind, w: &[String]) -> Option<Vec<Node>> {
                if w.is_empty() {
                    return Some(vec![]);
                }
                // (the longest first: `edge 8 "A.1"` is one thing)
                let mut v = fronts(of, w);
                v.sort_by_key(|x| std::cmp::Reverse(x.1));
                v.into_iter().find_map(|(n, k)| rest(of, &w[k..]).map(|mut r| {
                    r.insert(0, n);
                    r
                }))
            }
            (!w.is_empty()).then(|| rest(of, w)).flatten().map(Node::list)
        }
        Kind::Nested => {
            let c = command_of(&w.join(" "))?;
            Some(Node::new(Datum::Table(Fields { list: vec![Node::text(format!("{}:{}", c.space, c.verb))], named: c.fields.named })))
        }
        Kind::Free => (!w.is_empty() && w.len() % 2 == 0).then(|| {
            let named = w.chunks(2).map(|c| get(&Kind::Raw, &[c[1].trim_matches('"').to_string()]).map(|n| (c[0].clone(), Place::default(), n))).collect::<Option<Vec<_>>>()?;
            Some(Node::new(Datum::Table(Fields { list: vec![], named })))
        })?,
        Kind::Many(_) | Kind::Choice(_) | Kind::Path(..) | Kind::Records(_) | Kind::Behind(_) => None,
    }
}

/// the groups of an inner line; what a value took is gone
struct Line {
    groups: Vec<Option<Group>>,
}

/// the words are there and do not fit: the line is not this command
struct Unfit;

type Took = Result<Option<Node>, Unfit>;

impl Line {
    fn at(&self, word: &str) -> Option<usize> {
        self.groups.iter().position(|g| g.as_ref().is_some_and(|g| g.0 == word))
    }

    fn all(&mut self, word: &str) -> Vec<Vec<String>> {
        let mut out = vec![];
        while let Some(i) = self.at(word) {
            out.extend(self.groups[i].take().map(|g| g.1));
        }
        out
    }

    fn fits(v: Option<Node>) -> Took {
        v.map(Some).ok_or(Unfit)
    }

    fn take(&mut self, x: &'static Name) -> Took {
        if let Kind::Many(of) = &x.kind {
            let v = self.all(old_word(x).unwrap_or(""));
            if v.is_empty() {
                return Ok(None);
            }
            let mut v = v.iter().map(|w| get(of, w)).collect::<Option<Vec<_>>>().ok_or(Unfit)?;
            // (one mirror line is written as one, not as a list)
            return Ok(Some(if v.len() == 1 && (matches!(**of, Kind::Two(_)) || x.name == "about") { v.remove(0) } else { Node::list(v) }));
        }
        match (&x.old, &x.kind) {
            (_, Kind::Choice(all)) => self.choice(all),
            (_, Kind::Path(plain, all)) => self.path(Some(plain), all),
            (_, Kind::Records(names)) => self.records(names),
            (_, Kind::Behind(v)) => {
                let Some(i) = v.fixed.first().and_then(|f| self.at(f.0)) else { return Ok(None) };
                self.groups[i] = None;
                let mut known = vec![];
                add_words(v.names, &mut known);
                let mut side = Line { groups: vec![] };
                for g in self.groups.iter_mut().skip(i + 1) {
                    match g.take_if(|g| known.contains(&g.0.as_str())) {
                        Some(g) => side.groups.push(Some(g)),
                        None => break,
                    }
                }
                let mut got = vec![];
                for n in v.names {
                    got.extend(side.take(n)?.map(|x| (n.name, x)));
                }
                if side.groups.iter().any(Option::is_some) { Err(Unfit) } else { Ok(Some(tagged("", got))) }
            }
            (Old::Lead(w, lead), k) => {
                let lead: Vec<&str> = lead.split_whitespace().collect();
                let here = |g: &Option<Group>| g.as_ref().is_some_and(|g| g.0 == *w && g.1.len() >= lead.len() && g.1.iter().zip(&lead).all(|(a, b)| a == b));
                match self.groups.iter().position(here) {
                    None => Ok(None),
                    Some(i) => Line::fits(self.groups[i].take().and_then(|g| get(k, &g.1[lead.len()..]))),
                }
            }
            (Old::Spread(words) | Old::Steps(words), _) => {
                let v: Vec<Vec<String>> = words.iter().map(|w| self.all(w).concat()).collect();
                match () {
                    _ if v.iter().all(|v| v.is_empty()) => Ok(None),
                    _ if v.iter().all(|v| v.len() == 1) => Line::fits(point(&v.concat())),
                    // (a step that is not said is none)
                    _ if words.contains(&"dx") => Line::fits(point(&v.into_iter().map(|v| v.first().cloned().unwrap_or(String::from("0"))).collect::<Vec<_>>())),
                    _ => Err(Unfit),
                }
            }
            (Old::Itself, Kind::Word(all)) => {
                for (new, old) in all.iter().filter(|w| !w.1.is_empty()) {
                    let w: Vec<&str> = old.split_whitespace().collect();
                    if let Some(i) = self.groups.iter().position(|g| g.as_ref().is_some_and(|g| g.0 == w[0] && g.1 == w[1..])) {
                        self.groups[i] = None;
                        return Ok(Some(Node::text(*new)));
                    }
                }
                Ok(None)
            }
            (Old::As(w) | Old::Flag(w) | Old::Rest(w), k) => {
                let v = self.all(w);
                match v.is_empty() {
                    true => Ok(None),
                    // (`edge 7 edge 2` is `edge 7 2`)
                    false if v.len() > 1 && !matches!(k, Kind::Wholes | Kind::Points(..) | Kind::Rows(_) | Kind::All(_)) => Err(Unfit),
                    false => Line::fits(get(k, &v.concat())),
                }
            }
            _ => Ok(None),
        }
    }

    fn choice(&mut self, all: &'static [Variant]) -> Took {
        for v in all {
            // the fixed words, and what the last of them has behind it
            let mut places = vec![];
            for (w, more) in v.fixed {
                let more: Vec<&str> = more.split_whitespace().collect();
                let open = v.names.iter().any(|n| matches!(n.old, Old::Here));
                let fits = |g: &Group| g.0 == *w && if open { g.1.len() >= more.len() && g.1.iter().zip(&more).all(|(a, b)| a.trim_matches('"') == *b) } else { g.1.iter().map(|x| x.trim_matches('"')).eq(more.iter().copied()) };
                places.push(self.groups.iter().position(|g| g.as_ref().is_some_and(fits)).map(|i| (i, more.len())));
            }
            if places.iter().any(Option::is_none) {
                continue;
            }
            // (a name that must be there and is not: another variant)
            if v.names.iter().any(|n| n.need && matches!(n.old, Old::As(_)) && old_word(n).is_some_and(|w| self.at(w).is_none())) {
                continue;
            }
            // (a value that must stand behind the fixed word and does not: another variant)
            if v.names.iter().any(|n| matches!(n.old, Old::Here) && n.need) && places.last().and_then(|p| *p).is_some_and(|(i, n)| self.groups[i].as_ref().is_none_or(|g| g.1.len() <= n)) {
                continue;
            }
            let any = !v.fixed.is_empty() || v.names.iter().any(|n| match &n.old {
                Old::Spread(w) | Old::Steps(w) => w.iter().any(|w| self.at(w).is_some()),
                _ => old_word(n).is_some_and(|w| self.at(w).is_some()),
            });
            if !any {
                continue;
            }
            let mut behind: Vec<String> = vec![];
            for (i, n) in places.into_iter().flatten() {
                behind = self.groups[i].take().map(|g| g.1[n..].to_vec()).unwrap_or_default();
            }
            let mut named = vec![];
            for n in v.names {
                match n.old {
                    Old::Here if behind.len() >= width(&n.kind) => named.push((n.name, get(&n.kind, &behind.drain(..width(&n.kind)).collect::<Vec<_>>()).ok_or(Unfit)?)),
                    Old::Here => {}
                    _ => named.extend(self.take(n)?.map(|x| (n.name, x))),
                }
            }
            return if behind.is_empty() { Ok(Some(tagged(v.kind, named))) } else { Err(Unfit) };
        }
        Ok(None)
    }

    // the sides one behind the other: the first name of a side is its beginning, the others follow it
    fn path(&mut self, plain: Option<&&'static str>, all: &'static [Variant]) -> Took {
        let mut out: Vec<Node> = vec![];
        let mut i = 0;
        while i < self.groups.len() {
            let Some(g) = self.groups[i].clone() else {
                i += 1;
                continue;
            };
            if plain.is_some_and(|p| *p == g.0 || (*p == "points" && g.0 == "point")) {
                if g.1.is_empty() || g.1.len() % 2 == 1 {
                    return Err(Unfit);
                }
                out.extend(g.1.chunks(2).map(point).collect::<Option<Vec<_>>>().ok_or(Unfit)?);
                self.groups[i] = None;
            } else if let Some(v) = all.iter().find(|v| v.names.first().and_then(old_word) == Some(g.0.as_str())) {
                let words = |n: &Name| -> Vec<&'static str> {
                    match (&n.old, &n.kind) {
                        (Old::Itself, Kind::Word(w)) => w.iter().map(|w| w.1).filter(|w| !w.is_empty()).collect(),
                        _ => old_word(n).into_iter().collect(),
                    }
                };
                let known: Vec<&str> = v.names[1..].iter().flat_map(words).collect();
                let mut side = Line { groups: vec![self.groups[i].take()] };
                while let Some(g) = self.groups.get(i + 1).and_then(Clone::clone).filter(|g| known.contains(&g.0.as_str()) && side.at(&g.0).is_none()) {
                    side.groups.push(Some(g));
                    self.groups[i + 1] = None;
                    i += 1;
                }
                let mut named = vec![];
                for n in v.names {
                    named.extend(side.take(n)?.map(|x| (n.name, x)));
                }
                if side.groups.iter().any(Option::is_some) || v.names.iter().any(|n| n.need && !named.iter().any(|x| x.0 == n.name)) {
                    return Err(Unfit);
                }
                out.push(tagged(v.kind, named));
            }
            i += 1;
        }
        Ok((!out.is_empty()).then(|| Node::list(out)))
    }

    fn records(&mut self, names: &'static [Name]) -> Took {
        let first = names.first().and_then(old_word).unwrap_or("");
        let mut out = vec![];
        while let Some(i) = self.at(first) {
            let mut side = Line { groups: vec![self.groups[i].take()] };
            let mut k = i + 1;
            while let Some(g) = self.groups.get(k).and_then(Clone::clone).filter(|g| names[1..].iter().any(|n| old_word(n) == Some(g.0.as_str())) && side.at(&g.0).is_none()) {
                side.groups.push(Some(g));
                self.groups[k] = None;
                k += 1;
            }
            let mut named = vec![];
            for n in names {
                named.extend(side.take(n)?.map(|x| (n.name, x)));
            }
            out.push(tagged("", named));
        }
        Ok((!out.is_empty()).then(|| Node::list(out)))
    }
}

/// the words of an inner line in groups: a word the command knows, and what stands behind it up to the next one
fn grouped(v: &'static Verb, t: &[String]) -> Option<(Vec<(&'static str, Node)>, Line)> {
    let known = words_of(v);
    let ends: Vec<&str> = v.names.iter().filter(|n| matches!(n.old, Old::Rest(_))).filter_map(old_word).collect();
    let is = |w: &str| known.contains(&w) || w.split_once('=').is_some_and(|(a, _)| known.contains(&a));
    let (mut i, mut given) = (0, vec![]);
    for w in v.head.split_whitespace() {
        match w.strip_prefix('$') {
            None if t.get(i).is_some_and(|x| x == w) => i += 1,
            None => return None,
            Some(name) => {
                let x = v.names.iter().find(|x| x.name == name)?;
                if !x.need && t.get(i).is_none_or(|w| is(w)) {
                    continue;
                }
                let end = match x.kind {
                    Kind::Raw | Kind::Wholes | Kind::Rows(_) | Kind::All(_) | Kind::Free => (i..t.len()).find(|&k| is(&t[k])).unwrap_or(t.len()),
                    _ => (i + width(&x.kind)).min(t.len()),
                };
                given.push((x.name, get(&x.kind, &t[i..end])?));
                i = end;
            }
        }
    }
    let mut groups: Vec<Option<Group>> = vec![];
    // a word that another command with this first word knows, and this one does not: it is that other one (`array row A apart`)
    let first = v.head.split_whitespace().next();
    let others: Vec<&str> = VERBS.iter().filter(|o| o.head.split_whitespace().next() == first).flat_map(words_of).filter(|w| !known.contains(w)).collect();
    // the first word of a value may be a name of the command too: `mirrorpiece line 1 about line 2`
    let opens = |of: &str, w: &str| v.names.iter().any(|n| old_word(n) == Some(of) && matches!(match &n.kind { Kind::Many(of) => *of, k => k }, Kind::Spelled(all) if all.iter().any(|s| s.forms.iter().any(|f| f.split(' ').next() == Some(w)))));
    while i < t.len() {
        let w = &t[i];
        i += 1;
        if let Some(Some((_, more))) = groups.last_mut().filter(|g| g.as_ref().is_some_and(|g| g.1.is_empty() && opens(&g.0, w))) {
            more.push(w.clone());
            continue;
        }
        if ends.contains(&w.as_str()) {
            groups.push(Some((w.clone(), t[i..].to_vec())));
            break;
        }
        if others.contains(&w.as_str()) {
            return None;
        }
        match w.split_once('=').filter(|(a, _)| known.contains(a)) {
            Some((a, b)) => groups.push(Some((a.to_string(), if b.is_empty() { vec![] } else { vec![b.to_string()] }))),
            None if known.contains(&w.as_str()) => groups.push(Some((w.clone(), vec![]))),
            None => groups.last_mut()?.as_mut()?.1.push(w.clone()),
        }
    }
    Some((given, Line { groups }))
}

/// does this inner line say what this entry says: then as a command
fn as_verb(v: &'static Verb, t: &[String]) -> Option<Command> {
    let (mut given, mut line) = grouped(v, t)?;
    for f in v.flags {
        let i = line.at(f)?;
        if !line.groups[i].take()?.1.is_empty() {
            return None;
        }
    }
    // (what stands together behind a word is taken first: its words may stand before it too)
    for x in v.names.iter().filter(|n| matches!(n.kind, Kind::Behind(_))).chain(v.names.iter().filter(|n| !matches!(n.kind, Kind::Behind(_)))).chain(COMMON) {
        if let Ok(n) = line.take(x) {
            given.extend(n.map(|n| (x.name, n)));
        } else {
            return None;
        }
    }
    if line.groups.iter().any(Option::is_some) || v.names.iter().any(|n| n.need && !given.iter().any(|g| g.0 == n.name)) {
        return None;
    }
    // (in the order of the table)
    given.sort_by_key(|g| v.names.iter().position(|n| n.name == g.0).unwrap_or(v.names.len()));
    let named = given.into_iter().map(|(k, n)| (k.to_string(), Place::default(), n)).collect();
    Some(Command { at: Place::default(), space: v.space.to_string(), verb: v.verb.to_string(), fields: Fields { list: vec![], named }, binds: vec![] })
}

/// a word of an inner line for a comparison: numbers by what they are, lists of numbers written out
fn plain(w: &str) -> String {
    let w = w.trim_matches('"');
    if let Ok(v) = w.replace(',', ".").parse::<f64>() {
        if !w.contains(',') || w.matches(',').count() == 1 && w.contains('.') {
            return format!("{v:e}");
        }
    }
    match get(&Kind::Commas, &[w.to_string()]) {
        Some(n) if w.contains([',', '-']) => n.to_string(),
        _ => w.to_string(),
    }
}

/// do two inner lines say the same: the same words with the same values, in any order of the names
fn same(v: &'static Verb, a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let look = |s: &str| -> Option<Vec<(String, Vec<String>)>> {
        let t = tokens(s);
        let (given, line) = grouped(v, &t)?;
        let mut out: Vec<(String, Vec<String>)> = given.into_iter().map(|(k, n)| (k.to_string(), vec![n.to_string()])).collect();
        // where the order of the words has a meaning it stays: a side of an outline, a place of a tool
        let mut chain: Vec<&str> = vec![];
        v.names.iter().filter(|n| matches!(n.kind, Kind::Path(..) | Kind::Records(_))).for_each(|n| add_words(std::slice::from_ref(n), &mut chain));
        let mut sides: Vec<(String, Vec<String>)> = vec![];
        for (w, more) in line.groups.into_iter().flatten() {
            let w = if w == "point" { String::from("points") } else { w };
            // (quotes, a word `on` that may be left out, a step of nothing say nothing)
            let nothing = |m: &String| m == "on" || (matches!(w.as_str(), "dx" | "dy" | "dz") && m == "0e0");
            let more: Vec<String> = more.iter().flat_map(|m| m.trim_matches('"').split_whitespace()).map(|m| plain(m.trim_end_matches(','))).filter(|m| !nothing(m)).collect();
            if more.is_empty() && matches!(w.as_str(), "dx" | "dy" | "dz") {
                continue;
            }
            let ordered = chain.contains(&w.as_str());
            match if ordered { sides.last_mut().filter(|g| g.0 == w && w == "points") } else { out.iter_mut().find(|g| g.0 == w) } {
                Some(g) => g.1.extend(more),
                None if ordered => sides.push((w, more)),
                None => out.push((w, more)),
            }
        }
        out.sort();
        out.extend(sides);
        Some(out)
    };
    matches!((look(a), look(b)), (Some(a), Some(b)) if a == b)
}

/// an inner line (of the log, of a file in the old form) as a command; None: no entry of the table says it, or not all of it. What is
/// written is read again and compared: a command that comes back says the same as the line
pub(crate) fn command_of(line: &str) -> Option<Command> {
    let t = tokens(line);
    let first = t.first()?;
    VERBS.iter().filter(|v| v.head.split_whitespace().next() == Some(first)).find_map(|v| {
        let c = as_verb(v, &t)?;
        let back = checked(v, &c).ok()?;
        matches!(&back[..], [b] if same(v, line.trim(), b)).then_some(c)
    })
}

// ---------------------------------------------------------------- a command and what the program knows of it

/// does the command give a name for which the inner line has no word
pub(crate) fn renames(c: &Command) -> bool {
    find(&c.space, &c.verb).is_some_and(|v| v.names.iter().any(|n| matches!(n.old, Old::Rename) && named(&c.fields, n.name).is_some()))
}

/// every value of a command that speaks of a row
pub(crate) fn each_row(c: &mut Command, f: &mut dyn FnMut(&mut Node)) {
    fn value(k: &Kind, n: &mut Node, f: &mut dyn FnMut(&mut Node)) {
        match k {
            Kind::Row | Kind::RowName => f(n),
            Kind::Rows(_) => match &mut n.is {
                Datum::Table(t) if !matches!(t.list.first().map(|x| &x.is), Some(Datum::Str(s)) if s == "item" && !t.named.is_empty()) => t.list.iter_mut().for_each(f),
                _ => f(n),
            },
            Kind::Many(of) | Kind::Two(of) => match &mut n.is {
                // (one alone, or a list: a list has values without a name and none with one)
                Datum::Table(t) if t.named.is_empty() && !matches!(of, Kind::Row) => t.list.iter_mut().for_each(|x| value(if matches!(k, Kind::Many(_)) { k } else { of }, x, f)),
                Datum::Table(t) if t.named.is_empty() => t.list.iter_mut().for_each(|x| value(of, x, f)),
                _ => value(of, n, f),
            },
            Kind::Either(all) => all.iter().filter(|k| !matches!(k, Kind::Num | Kind::Whole)).for_each(|k| value(k, n, f)),
            Kind::Spelled(all) => {
                if let Datum::Table(t) = &mut n.is {
                    if let Some(s) = all.iter().find(|s| matches!(t.list.first().map(|x| &x.is), Some(Datum::Str(w)) if w.eq_ignore_ascii_case(s.kind))) {
                        names(s.names, t, f);
                    }
                }
            }
            Kind::All(of) => {
                if let Datum::Table(t) = &mut n.is {
                    match t.named.is_empty() {
                        true => t.list.iter_mut().for_each(|x| value(of, x, f)),
                        false => value(of, n, f),
                    }
                }
            }
            Kind::Choice(all) => {
                if let Datum::Table(t) = &mut n.is {
                    if let Some(s) = all.iter().find(|s| matches!(t.list.first().map(|x| &x.is), Some(Datum::Str(w)) if w.eq_ignore_ascii_case(s.kind))) {
                        names(s.names, t, f);
                    }
                }
            }
            _ => {}
        }
    }
    fn names(all: &'static [Name], t: &mut Fields, f: &mut dyn FnMut(&mut Node)) {
        for (k, _, n) in &mut t.named {
            if let Some(x) = all.iter().find(|x| x.name.eq_ignore_ascii_case(k)) {
                value(&x.kind, n, f);
            }
        }
    }
    if let Some(v) = find(&c.space, &c.verb) {
        names(v.names, &mut c.fields, f);
    }
}

/// a command as it was written, with what the inner line says besides (defaults that were filled in, the selected rows)
pub(crate) fn completed(said: &Command, full: &Command) -> Command {
    let Some(v) = find(&said.space, &said.verb) else { return said.clone() };
    let mut out = said.clone();
    let has = |n: &str| named(&said.fields, n).is_some();
    for (k, at, n) in &full.fields.named {
        // (another way to say a thing that is said: radius for diameter)
        let other = v.one_of.iter().chain(v.other).any(|set| set.contains(&k.as_str()) && set.iter().any(|x| has(x)));
        if !has(k) && !other && (v.names.iter().any(|x| x.name == k) || COMMON.iter().any(|x| x.name == k)) {
            out.fields.named.push((k.clone(), *at, n.clone()));
        }
    }
    // (the name the row got: Plate, said, became Plate.1)
    if let (Some(n), true) = (named(&full.fields, "name"), named(&full.fields, "exact").is_some()) {
        out.fields.named.iter_mut().filter(|x| x.0.eq_ignore_ascii_case("name")).for_each(|x| x.2 = n.clone());
    }
    out.fields.named.sort_by_key(|g| v.names.iter().position(|n| n.name.eq_ignore_ascii_case(&g.0)).unwrap_or(v.names.len()));
    out
}

/// `params.x` where a number stands is written as the name alone, "x": that is how a number names a parameter
pub(crate) fn plain_params(c: &mut Command) {
    fn all(n: &mut Node) {
        match &mut n.is {
            Datum::Param(p) => n.is = Datum::Str(std::mem::take(p)),
            Datum::Table(t) => t.list.iter_mut().for_each(all),
            _ => {}
        }
    }
    let Some(v) = find(&c.space, &c.verb) else { return };
    for (k, _, n) in &mut c.fields.named {
        if v.names.iter().any(|x| x.name.eq_ignore_ascii_case(k) && matches!(x.kind, Kind::Num | Kind::Whole | Kind::Step | Kind::Point(..) | Kind::Points(..) | Kind::Wholes | Kind::Commas)) {
            all(n);
        }
    }
}

/// without what the program found itself and can find again (the body of a tool, the outlines of a text): with parameters it may be another
pub(crate) fn without_found(mut c: Command, said: Option<&Command>) -> Command {
    if let Some(v) = find(&c.space, &c.verb) {
        c.fields.named.retain(|(k, ..)| !v.names.iter().any(|x| x.name == k && (x.found || (x.name == "places" && said.is_some()))) || said.is_some_and(|s| named(&s.fields, k).is_some()));
    }
    c
}

// ---------------------------------------------------------------- the reference

/// the names of this command that must be there unless one of these others is
fn unless(v: &Verb) -> impl Iterator<Item = (&'static str, &'static [&'static str])> + '_ {
    crate::verbs_table::UNLESS.iter().filter(move |u| (u.0, u.1) == (v.space, v.verb)).map(|u| (u.2, u.3))
}

/// what a command takes, a line for each name
pub(crate) fn about(v: &Verb) -> String {
    let mut out = format!("{}:{}   {}\n", v.space, v.verb, v.about);
    for n in v.names {
        out += &format!("  {}{} = {}   {}\n", n.name, if n.need { " (needed)" } else { "" }, shown(&n.kind), n.about);
    }
    for set in v.one_of {
        out += &format!("  exactly one of: {}\n", set.join(", "));
    }
    for (name, others) in unless(v) {
        out += &format!("  {name} is needed unless one of these is there: {}\n", others.join(", "));
    }
    out + &format!("  example: {}\n", v.example)
}

/// the reference of a space, of one command, or of all of them ("")
pub(crate) fn reference(what: &str) -> Option<String> {
    let what = what.trim();
    let (space, verb) = what.split_once(':').unwrap_or((what, ""));
    let once = |i: usize, v: &Verb| !VERBS[..i].iter().any(|w| (w.space, w.verb) == (v.space, v.verb));
    let out: Vec<String> = VERBS.iter().enumerate().filter(|(i, v)| once(*i, v)).map(|x| x.1).filter(|v| (space.is_empty() || v.space.eq_ignore_ascii_case(space)) && (verb.is_empty() || v.verb.eq_ignore_ascii_case(verb))).map(about).collect();
    (!out.is_empty()).then(|| out.join("\n"))
}

/// the table old line -> command of the specification, as Markdown (`cadaster --commands table`)
pub(crate) fn old_and_new() -> String {
    fn kind(k: &Kind) -> String {
        match k {
            Kind::Spelled(s) if s[0].kind == "top" => String::from("FACE"),
            Kind::Either(e) if matches!(e.last(), Some(Kind::Spelled(_))) => String::from("OUTLINE"),
            Kind::Path(_, s) if !s.is_empty() => String::from("PATH"),
            Kind::Num => String::from("N"),
            Kind::Whole | Kind::Step => String::from("n"),
            Kind::Yes | Kind::OnOff => String::from("bool"),
            Kind::Row | Kind::RowName => String::from("ROW"),
            Kind::Rows(_) => String::from("ROWS"),
            Kind::Text | Kind::Quoted => String::from("text"),
            Kind::Raw => String::from("raw"),
            Kind::Wholes | Kind::Commas | Kind::Ids => String::from("{n, ...}"),
            Kind::Point(_, s) => s[s.find('{').unwrap_or(0)..].to_string(),
            Kind::Points(_, s) => format!("{{{s}, ...}}"),
            Kind::Two(k) => format!("{{{0}, {0}}}", kind(k)),
            Kind::Many(k) => format!("{} or a list of them", kind(k)),
            Kind::InRegions => String::from("{{x, y}, ...}"),
            Kind::Either(all) => all.iter().map(kind).collect::<Vec<_>>().join(" / "),
            Kind::All(k) => format!("{{{}, ...}}", kind(k)),
            Kind::Behind(v) => table_shown("", v.names),
            Kind::Nested => String::from("{\"space:verb\", ...}"),
            k => shown(k).replace("a list of ", ""),
        }
    }
    fn was(n: &Name) -> String {
        match &n.old {
            Old::As(w) | Old::Flag(w) | Old::Rest(w) => format!("`{w}`"),
            Old::Lead(w, more) => format!("`{w} {more}`"),
            Old::Itself => String::from("the bare word"),
            Old::Spread(w) | Old::Steps(w) => format!("`{}`", w.join(" ")),
            Old::Here => String::from("behind the word"),
            Old::Own => String::from("words of its own"),
            Old::Before(_) => String::from("new: what was active"),
            Old::Owner => String::from("new"),
            Old::Rename => String::from("new: a rename behind it"),
        }
    }
    let mut out = String::from("| old | command | names: kind (old word) |\n|---|---|---|\n");
    for (_, v) in VERBS.iter().enumerate().filter(|(i, v)| !VERBS[..*i].iter().any(|w| (w.space, w.verb) == (v.space, v.verb))) {
        let old = std::iter::once(v.head).chain(v.flags.iter().copied()).collect::<Vec<_>>().join(" ... ");
        let names: Vec<String> = v.names.iter().map(|n| format!("{}{}: {} ({})", n.name, if n.need { "!" } else { "" }, kind(&n.kind), was(n))).collect();
        out += &format!("| `{old}` | `{}:{}` | {} |\n", v.space, v.verb, if names.is_empty() { String::from("none") } else { names.join("; ") }.replace(" | ", " \\| "));
    }
    out
}

#[cfg(test)]
#[path = "verbs_tests.rs"]
mod tests;
