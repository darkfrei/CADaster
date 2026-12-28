//! THE PARAMETERS OF A PROJECT, and the formulas over them (docs/spec-luaml-commands.md, 4 and 10).
//!
//!     params.wall = 2                          declares a parameter with its starting value
//!     params.inner = {"sub", 80, "wall"}       a formula: the operation, then the operands; a string is the name of a parameter
//!     param:set { wall = 3 }                   another value: the project is built anew with it (verbs_files.rs `set_params`)
//!     cadaster --open f.cdf --param wall=3     the same for a run, before the first command
//!
//! A formula is data: a table that is worked out here, nothing else can be said in it. The values stand in `Params`; a command gets them
//! through the environment of the translation (verbs.rs `Env`).
use crate::luaml::{Datum, Fault, Node, Place};
use std::collections::HashMap;

/// what a parameter is worth
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    Num(f64),
    Text(String),
    Yes(bool),
}

impl Value {
    pub(crate) fn node(&self, at: Place) -> Node {
        Node { at, is: match self {
            Value::Num(v) => Datum::Num(format!("{v}")),
            Value::Text(s) => Datum::Str(s.clone()),
            Value::Yes(b) => Datum::Bool(*b),
        } }
    }
}

/// how many operands an operation takes: at least, at most
pub(crate) const OPERATIONS: [(&str, usize, usize); 22] = [
    ("add", 2, usize::MAX), ("mul", 2, usize::MAX), ("min", 2, usize::MAX), ("max", 2, usize::MAX),
    ("sub", 2, 2), ("div", 2, 2), ("pow", 2, 2), ("mod", 2, 2), ("atan2", 2, 2),
    ("neg", 1, 1), ("abs", 1, 1), ("sqrt", 1, 1), ("floor", 1, 1), ("ceil", 1, 1), ("round", 1, 1),
    ("sin", 1, 1), ("cos", 1, 1), ("tan", 1, 1), ("asin", 1, 1), ("acos", 1, 1), ("atan", 1, 1),
    ("pi", 0, 0),
];

pub(crate) fn operations() -> String {
    OPERATIONS.map(|o| o.0).join(", ")
}

fn no<T>(at: Place, why: impl Into<String>) -> Result<T, Fault> {
    Err(Fault { at, why: why.into() })
}

/// the name of a parameter in a value: `params.x`, {"param", "x"}
pub(crate) fn named(n: &Node) -> Option<&str> {
    match &n.is {
        Datum::Param(p) => Some(p),
        Datum::Table(t) if t.named.is_empty() => match &t.list[..] {
            [Node { is: Datum::Str(a), .. }, Node { is: Datum::Str(b), .. }] if a == "param" => Some(b),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) type Values = HashMap<String, Value>;

/// the value of a parameter by its name
pub(crate) fn value_of<'a>(name: &str, values: &'a Values, at: Place) -> Result<&'a Value, Fault> {
    if let Some(v) = values.get(&name.to_lowercase()) {
        return Ok(v);
    }
    let mut known: Vec<&str> = values.keys().map(String::as_str).collect();
    known.sort_unstable();
    let near = crate::verbs::nearest(name, known.iter().copied()).map(|n| format!("; is it {n}?")).unwrap_or_default();
    let list = if known.is_empty() { String::from("the project has none; one is declared so, before it is used: params.") + name + " = 5" } else { format!("there are: {}", known.join(", ")) };
    no(at, format!("there is no parameter {name}{near}{} {list}", if near.is_empty() { ":" } else { "" }))
}

/// a number, the name of a parameter, or a formula: worked out
pub(crate) fn number(n: &Node, values: &Values) -> Result<f64, Fault> {
    if let Some(p) = named(n) {
        return number_of(p, values, n.at);
    }
    match &n.is {
        Datum::Num(x) => x.parse().map_err(|_| Fault { at: n.at, why: format!("{x} is not a number") }),
        Datum::Str(p) if crate::pairs::is_number(p) => no(n.at, format!("a number stands without quotes: {p}")),
        Datum::Str(p) if crate::verbs::in_code() => no(n.at, format!("here must be a number, and it is the text \"{p}\"")),
        Datum::Str(p) => number_of(p, values, n.at),
        Datum::Table(t) if t.named.is_empty() => {
            let Some(Datum::Str(op)) = t.list.first().map(|x| &x.is) else { return no(n.at, "a formula has its operation first: {\"mul\", 2, 3}") };
            let Some((op, least, most)) = OPERATIONS.iter().find(|o| o.0.eq_ignore_ascii_case(op)) else {
                let near = crate::verbs::nearest(op, OPERATIONS.iter().map(|o| o.0)).map(|n| format!(" (\"{n}\"?)")).unwrap_or_default();
                return no(n.at, format!("a table here is a formula, and there is no operation \"{op}\"{near}: {}", operations()));
            };
            let v = &t.list[1..];
            if v.len() < *least || v.len() > *most {
                let want = match (*least, *most) {
                    (2, usize::MAX) => String::from("two operands or more"),
                    (0, _) => String::from("none"),
                    (1, _) => String::from("one operand"),
                    (k, _) => format!("{k} operands"),
                };
                return no(n.at, format!("\"{op}\" takes {want}, here are {}", v.len()));
            }
            let v = v.iter().map(|x| number(x, values)).collect::<Result<Vec<f64>, Fault>>()?;
            work(op, &v, n.at)
        }
        Datum::Word(w) => no(n.at, format!("{w} stands without quotes: that is a handle, the name of a thing. A parameter stands in quotes where a number is expected: \"{w}\"")),
        _ => no(n.at, "here must be a number, the name of a parameter, or a formula"),
    }
}

fn number_of(name: &str, values: &Values, at: Place) -> Result<f64, Fault> {
    match value_of(name, values, at)? {
        Value::Num(v) => Ok(*v),
        Value::Text(s) => no(at, format!("the parameter {name} is the text \"{s}\", and here must be a number")),
        Value::Yes(b) => no(at, format!("the parameter {name} is {b}, and here must be a number")),
    }
}

fn work(op: &str, v: &[f64], at: Place) -> Result<f64, Fault> {
    // whole quarter turns are exact
    let turn = |f: fn(f64) -> f64, shift: f64| {
        let q = (v[0] + shift).rem_euclid(360.0);
        match q {
            0.0 | 180.0 => 0.0,
            90.0 => 1.0,
            270.0 => -1.0,
            _ => f(v[0].to_radians()),
        }
    };
    let r = match op {
        "add" => v.iter().sum(),
        "mul" => v.iter().product(),
        "min" => v.iter().copied().fold(f64::INFINITY, f64::min),
        "max" => v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        "sub" => v[0] - v[1],
        "div" if v[1] == 0.0 => return no(at, "a division by zero"),
        "div" => v[0] / v[1],
        "pow" => v[0].powf(v[1]),
        "mod" if v[1] == 0.0 => return no(at, "a division by zero"),
        "mod" => v[0].rem_euclid(v[1]),
        "atan2" => v[0].atan2(v[1]).to_degrees(),
        "neg" => -v[0],
        "abs" => v[0].abs(),
        "sqrt" if v[0] < 0.0 => return no(at, format!("the root of {}, which is below zero", v[0])),
        "sqrt" => v[0].sqrt(),
        "floor" => v[0].floor(),
        "ceil" => v[0].ceil(),
        "round" => v[0].round(),
        "sin" => turn(f64::sin, 0.0),
        "cos" => turn(f64::cos, 90.0),
        "tan" => v[0].to_radians().tan(),
        "asin" | "acos" if v[0].abs() > 1.0 => return no(at, format!("\"{op}\" takes a number from -1 to 1, not {}", v[0])),
        "asin" => v[0].asin().to_degrees(),
        "acos" => v[0].acos().to_degrees(),
        "atan" => v[0].atan().to_degrees(),
        _ => std::f64::consts::PI,
    };
    if !r.is_finite() {
        return no(at, format!("\"{op}\" gives no finite number here"));
    }
    Ok(if r == 0.0 { 0.0 } else { r })
}

// ---------------------------------------------------------------- the parameters of a project

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Param {
    pub name: String,
    /// as it is declared
    pub start: Node,
    /// what `param:set` said
    pub set: Option<Node>,
    pub value: Value,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Params {
    pub all: Vec<Param>,
    /// what a file or the command line says for parameters that are declared later in the text
    pub ahead: Vec<(String, Node)>,
}

impl Params {
    pub(crate) fn values(&self) -> Values {
        self.all.iter().map(|p| (p.name.to_lowercase(), p.value.clone())).collect()
    }

    pub(crate) fn find(&self, name: &str) -> Option<&Param> {
        self.all.iter().find(|p| p.name.eq_ignore_ascii_case(name))
    }

    fn work_out(n: &Node, values: &Values) -> Result<Value, Fault> {
        match &n.is {
            Datum::Str(s) => Ok(Value::Text(s.clone())),
            Datum::Bool(b) => Ok(Value::Yes(*b)),
            _ => match named(n) {
                Some(p) => value_of(p, values, n.at).cloned(),
                None => number(n, values).map(Value::Num),
            },
        }
    }

    /// `params.x = value`
    pub(crate) fn declare(&mut self, name: &str, start: &Node) -> Result<(), Fault> {
        if self.find(name).is_some() {
            return no(start.at, format!("the parameter {name} is declared already; param:set {{ {name} = ... }} gives it another value"));
        }
        if OPERATIONS.iter().any(|o| o.0.eq_ignore_ascii_case(name)) || name.eq_ignore_ascii_case("param") {
            return no(start.at, format!("{name} is an operation of the formulas and cannot be the name of a parameter"));
        }
        let own = Params::work_out(start, &self.values())?;
        let set = self.ahead.iter().position(|a| a.0.eq_ignore_ascii_case(name)).map(|i| self.ahead.remove(i).1).filter(|n| n.to_string() != start.to_string());
        let value = match &set {
            Some(n) => Params::work_out(n, &self.values())?,
            None => own,
        };
        self.all.push(Param { name: name.to_string(), start: start.clone(), set, value });
        Ok(())
    }

    /// other values for declared parameters: all of them worked out anew, in the order they need each other. A circle is refused
    pub(crate) fn with(&self, changes: &[(String, Node)]) -> Result<Params, Fault> {
        let mut out = self.clone();
        for (name, n) in changes {
            let names: Vec<String> = out.all.iter().map(|p| p.name.clone()).collect();
            let Some(p) = out.all.iter_mut().find(|p| p.name.eq_ignore_ascii_case(name)) else {
                let near = crate::verbs::nearest(name, names.iter().map(String::as_str)).map(|n| format!("; is it {n}?")).unwrap_or_default();
                return no(n.at, format!("there is no parameter {name}{near} {}", if names.is_empty() { String::from("The project declares none (params.x = 5)") } else { format!("The parameters: {}", names.join(", ")) }));
            };
            // (the starting value again is no change)
            p.set = Some(n.clone()).filter(|n| n.to_string() != p.start.to_string());
        }
        let mut values = Values::new();
        for i in 0..out.all.len() {
            let mut way = vec![];
            out.follow(i, &mut values, &mut way)?;
        }
        for p in &mut out.all {
            if let Some(v) = values.get(&p.name.to_lowercase()) {
                p.value = v.clone();
            }
        }
        Ok(out)
    }

    // the value of parameter i after those it is made of; `way`: how it was come to
    fn follow(&self, i: usize, values: &mut Values, way: &mut Vec<usize>) -> Result<(), Fault> {
        let p = &self.all[i];
        let key = p.name.to_lowercase();
        if values.contains_key(&key) {
            return Ok(());
        }
        let n = p.set.as_ref().unwrap_or(&p.start);
        if let Some(k) = way.iter().position(|w| *w == i) {
            let circle: Vec<&str> = way[k..].iter().chain([&i]).map(|w| self.all[*w].name.as_str()).collect();
            return no(n.at, format!("the parameters go round in a circle: {}", circle.join(" -> ")));
        }
        way.push(i);
        let mut uses = vec![];
        used(n, true, &mut uses);
        for u in uses {
            if let Some(k) = self.all.iter().position(|p| p.name.eq_ignore_ascii_case(&u)) {
                self.follow(k, values, way)?;
            }
        }
        way.pop();
        let v = Params::work_out(n, values)?;
        values.insert(key, v);
        Ok(())
    }

    /// what `param:set` said, as the command that stands behind the declarations in a file
    pub(crate) fn set_line(&self) -> Option<String> {
        let v: Vec<String> = self.all.iter().filter_map(|p| p.set.as_ref().map(|n| format!("{} = {n}", p.name))).collect();
        (!v.is_empty()).then(|| format!("param:set {{ {} }}", v.join(", ")))
    }

    /// a line for each: its value, and what it was declared with when that is another
    pub(crate) fn said(&self) -> String {
        let one = |v: &Value| v.node(Place::default()).to_string();
        self.all.iter().map(|p| {
            let how = p.set.as_ref().unwrap_or(&p.start).to_string();
            let formula = if how == one(&p.value) { String::new() } else { format!(" = {how}") };
            let was = if p.set.is_some() { format!("   (declared {})", p.start) } else { String::new() };
            format!("{} = {}{formula}{was}", p.name, one(&p.value))
        }).collect::<Vec<_>>().join("\n")
    }
}

/// the parameters a value names. `top`: a text alone is a text there
fn used(n: &Node, top: bool, out: &mut Vec<String>) {
    if let Some(p) = named(n) {
        return out.push(p.to_string());
    }
    match &n.is {
        Datum::Str(s) if !top => out.push(s.clone()),
        Datum::Table(t) => t.list.iter().skip(1).for_each(|x| used(x, false, out)),
        _ => {}
    }
}

/// `x=7`, `size=M8`, `x={"mul", "wall", 2}` of the command line
pub(crate) fn given(word: &str) -> Result<(String, Node), String> {
    let how = "it is: --param wall=3";
    let (name, value) = word.split_once('=').ok_or(format!("--param {word}: {how}"))?;
    let (name, value) = (name.trim(), value.trim());
    let read = |v: &str| match crate::luaml::read_commands(&format!("params.{name} = {v}")) {
        Ok(p) => match &p[..] {
            [crate::luaml::Piece::Param(_, n)] if !matches!(n.is, Datum::Word(_)) => Ok(n.clone()),
            _ => Err(String::new()),
        },
        Err(f) => Err(f.why),
    };
    // (a text needs no quotes here: the shell eats them)
    let n = read(value).or_else(|_| read(&crate::luaml::quote(value))).map_err(|e| format!("--param {word}: {e}; {how}"))?;
    Ok((name.to_string(), n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::luaml::{read_commands, Piece};

    fn all(text: &str) -> Result<Params, String> {
        let mut p = Params::default();
        for x in read_commands(text).map_err(|f| f.to_string())? {
            if let Piece::Param(name, n) = x {
                p.declare(&name, &n).map_err(|f| f.to_string())?;
            }
        }
        Ok(p)
    }
    fn num(p: &Params, name: &str) -> f64 {
        match p.find(name).unwrap().value {
            Value::Num(v) => v,
            _ => f64::NAN,
        }
    }
    fn one(text: &str) -> Result<f64, String> {
        all(&format!("params.wall = 2\nparams.gap = 0.5\nparams.t = \"M8\"\nparams.x = {text}")).map(|p| num(&p, "x"))
    }

    #[test]
    fn every_operation() {
        for (f, v) in [
            ("{\"add\", 1, 2, \"wall\"}", 5.0), ("{\"mul\", {\"add\", \"wall\", \"gap\"}, 2}", 5.0), ("{\"sub\", 1, \"wall\"}", -1.0), ("{\"div\", 1, 4}", 0.25), ("{\"pow\", 2, 10}", 1024.0),
            ("{\"mod\", -1, 5}", 4.0), ("{\"min\", 3, \"wall\", 7}", 2.0), ("{\"max\", 3, \"wall\", 7}", 7.0), ("{\"neg\", \"wall\"}", -2.0), ("{\"abs\", -3}", 3.0), ("{\"sqrt\", 16}", 4.0),
            ("{\"floor\", 2.7}", 2.0), ("{\"ceil\", 2.1}", 3.0), ("{\"round\", 2.5}", 3.0), ("{\"sin\", 90}", 1.0), ("{\"cos\", 180}", -1.0), ("{\"cos\", 90}", 0.0), ("{\"tan\", 0}", 0.0),
            ("{\"asin\", 1}", 90.0), ("{\"acos\", 1}", 0.0), ("{\"atan\", 1}", 45.0), ("{\"atan2\", 1, 0}", 90.0), ("{\"pi\"}", std::f64::consts::PI), ("params.wall", 2.0), ("params[\"wall\"]", 2.0), ("{\"param\", \"wall\"}", 2.0),
        ] {
            assert_eq!(one(f), Ok(v), "{f}");
        }
        assert!((one("{\"sin\", 30}").unwrap() - 0.5).abs() < 1e-15);
    }

    #[test]
    fn what_cannot_be_worked_out_says_why_and_where() {
        for (f, w) in [
            ("{\"div\", 1, {\"sub\", \"wall\", 2}}", "line 4, column 12: a division by zero"), ("{\"sqrt\", -1}", "below zero"), ("{\"asin\", 2}", "from -1 to 1"), ("{\"pow\", 10, 400}", "no finite number"),
            ("{\"times\", 1, 2}", "no operation \"times\""), ("{\"add\", 1}", "two operands or more"), ("{\"sin\", 1, 2}", "takes one operand"), ("{\"mul\", \"wal\", 2}", "there is no parameter wal; is it wall?"),
            ("{\"mul\", \"t\", 2}", "is the text \"M8\""), ("{\"mul\", wall, 2}", "without quotes: that is a handle"), ("{\"mul\", \"x\", 2}", "there is no parameter x"), ("wall * 2", "an expression"),
        ] {
            let e = one(f).unwrap_err();
            assert!(e.contains(w), "{f}: {e}");
        }
        assert!(all("params.a = 1\nparams.A = 2").unwrap_err().contains("line 2, column 12: the parameter A is declared already"));
        assert!(all("params.mul = 1").unwrap_err().contains("an operation of the formulas"));
    }

    #[test]
    fn other_values_and_circles() {
        let p = all("params.wall = 2\nparams.gap = {\"mul\", \"wall\", 2}\nparams.d = {\"add\", \"gap\", 1}").unwrap();
        let q = p.with(&[given("wall=3").unwrap()]).unwrap();
        assert_eq!((num(&q, "gap"), num(&q, "d"), q.set_line().unwrap().as_str()), (6.0, 7.0, "param:set { wall = 3 }"));
        assert_eq!(q.with(&[given("wall=2").unwrap()]).unwrap(), p, "the starting value again is no change");
        let e = p.with(&[given("wall={\"add\", \"d\", 1}").unwrap()]).unwrap_err().why;
        assert!(e.contains("wall -> d -> gap -> wall"), "{e}");
        assert!(p.with(&[given("wal=3").unwrap()]).unwrap_err().why.contains("is it wall?"));
        assert_eq!(given("size=M8 x 1").unwrap().1.is, Datum::Str(String::from("M8 x 1")));
        assert!(given("size").is_err() && given("1x=3").is_err());
    }
}
