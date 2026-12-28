// WHERE SOMETHING STANDS, BY A POINT AND A DIRECTION; the direction by numbers or as another point:
//
//   sketch at 10 0 5 direction 1 0 1        sketch at 10 0 5 towards 40 0 35       a plane square to it, its normal that way
//   negative hole diameter 5 depth 12 at 48 0 50 direction -1 0 0                  a hole that goes that way
//   negative hole diameter 5 at 0 0 0 towards 0 0 20                               as deep as it is to that point
//   cylinder from 0 0 0 to 30 0 40 diameter 10 inner 6                             a rod, a tube
//
// The first two are written into the log as the lines with numbers that were there before (origin, axes, normal). The axes of the plane:
// the axis of the project that lies nearest to it is laid into it, so one of U and V is horizontal, vertical or frontal, and V points up.
use super::*;
use crate::pairs::{self, num_text, Norm};

type V3 = [f64; 3];

const PLANE: &str = "sketch at 10 0 5 direction 1 0 1   or   sketch at 10 0 5 towards 40 0 35   (also: sketch add|cut at ..., origin_lines on|off, name <text>)";
const ROD: &str = "cylinder from 0 0 0 to 30 0 40 diameter 10   or, a tube:   cylinder from 0 0 0 to 30 0 40 diameter 10 inner 6 name Rail";

pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub(crate) fn unit(v: V3) -> Option<V3> {
    let l = dot(v, v).sqrt();
    (l.is_finite() && l > num!(guard.direction.boolean)).then(|| v.map(|x| x / l))
}

/// U and V of a plane with this normal: the axis of the project nearest to the plane is laid into it (`level`: always the one that
/// points up, so U is horizontal), turned so that V points up rather than down
pub(crate) fn axes(n: V3, up: usize, level: bool) -> [V3; 2] {
    let axis = |k: usize| -> V3 { std::array::from_fn(|i| if i == k { 1.0 } else { 0.0 }) };
    let near = num!(angle.parallel.model);
    // the axis up first, then X, Y, Z: the first of those that lie equally near
    let order: Vec<usize> = std::iter::once(up).chain((0..3).filter(|k| *k != up)).collect();
    let mut best = order[0];
    for k in &order[1..] {
        if (level && 1.0 - n[best].abs() > near) || n[*k].abs() >= n[best].abs() - near {
            continue;
        }
        best = *k;
    }
    let laid = |k: usize| unit(std::array::from_fn(|i| axis(k)[i] - n[i] * n[k])).unwrap_or(axis((k + 1) % 3));
    let [mut u, mut v] = if best == up { let v = laid(up); [cross(v, n), v] } else { let u = laid(best); [u, cross(n, u)] };
    if v[up] < -near {
        (u, v) = (u.map(|x| -x), v.map(|x| -x));
    }
    // (no -0 and no last digits in the log)
    let clean = |a: V3| a.map(|x| if x.abs() < num!(guard.direction.model) { 0.0 } else { x });
    [clean(u), clean(v)]
}

/// three numbers after the word at i
fn three(w: &[String], i: usize) -> Option<V3> {
    let v: Vec<f64> = w.get(i + 1..i + 4)?.iter().map(|x| x.replace(',', ".").parse::<f64>().ok().filter(|v| v.is_finite())).collect::<Option<_>>()?;
    Some([v[0], v[1], v[2]])
}
pub(crate) fn text(v: V3) -> String {
    v.map(num_text).join(" ")
}

/// the point and the direction of a line, the words that say them taken out of it. None: it has none of these words
struct Aim {
    at: V3,
    way: V3,
    /// how far it is to the point after `towards`
    far: Option<f64>,
    left: Vec<String>,
}

fn aim(cmd: &str, form: &str, no_point: Option<V3>) -> Result<Option<Aim>, String> {
    let wrong = |why: &str| format!("{}: {why}. It is: {form}", cmd.split_whitespace().next().unwrap_or(""));
    let mut w = pairs::tokens(cmd);
    let place = |w: &[String], name: &str| w.iter().position(|x| x == name);
    let (d, t) = (place(&w, "direction"), place(&w, "towards"));
    let i = match (d, t) {
        (None, None) => return Ok(None),
        (Some(_), Some(_)) => return Err(wrong("direction or towards, not both")),
        (Some(i), None) | (None, Some(i)) => i,
    };
    let to = three(&w, i).ok_or_else(|| wrong(&format!("{} needs three numbers", w[i])))?;
    w.drain(i..i + 4);
    let at = match place(&w, "at").or_else(|| place(&w, "origin")) {
        Some(k) => {
            let p = three(&w, k).ok_or_else(|| wrong("at needs a point: x y z"))?;
            w.drain(k..k + 4);
            p
        }
        None => no_point.ok_or_else(|| wrong("the point is missing: at x y z"))?,
    };
    if let Some(x) = ["at", "origin", "normal", "x_axis", "y_axis", "direction", "towards"].iter().find(|x| place(&w, x).is_some()) {
        return Err(wrong(&format!("{x} does not go with it: the point and the direction say the plane")));
    }
    let v = if t.is_some() { std::array::from_fn(|k| to[k] - at[k]) } else { to };
    let way = unit(v).ok_or_else(|| wrong(if t.is_some() { "the two points are one: no direction" } else { "the direction has no length" }))?;
    Ok(Some(Aim { at, way, far: t.map(|_| dot(v, v).sqrt()), left: w }))
}

pub(crate) fn is_rod(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("cylinder")
}

/// such a line in the pair form: it goes through as it is
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

struct Rod {
    from: V3,
    to: V3,
    out: f64,
    inner: Option<f64>,
    name: Option<String>,
    exact: bool,
}

fn rod(cmd: &str) -> Result<Rod, String> {
    let wrong = |why: &str| format!("cylinder: {why}. It is: {ROD}");
    let w = pairs::tokens(cmd);
    let (mut from, mut to, mut out, mut inner, mut name, mut exact) = (None, None, None, None, None, false);
    let known = ["from", "to", "diameter", "inner", "name", pairs::EXACT];
    let mut i = 1;
    while i < w.len() {
        let size = || w.get(i + 1).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0).ok_or_else(|| wrong(&format!("{} needs a size in mm above 0", w[i])));
        let twice = match w[i].as_str() { "from" => from.is_some(), "to" => to.is_some(), "diameter" => out.is_some(), "inner" => inner.is_some(), "name" => name.is_some(), _ => false };
        if twice {
            return Err(wrong(&format!("{} is given twice", w[i])));
        }
        i += match w[i].as_str() {
            "from" => { from = Some(three(&w, i).ok_or_else(|| wrong("from needs a point: x y z"))?); 4 }
            "to" => { to = Some(three(&w, i).ok_or_else(|| wrong("to needs a point: x y z"))?); 4 }
            "diameter" => { out = Some(size()?); 2 }
            "inner" => { inner = Some(size()?); 2 }
            // (as in other lines a name may have several words)
            "name" => {
                let n = w[i + 1..].iter().take_while(|x| !known.contains(&x.as_str())).count();
                name = Some(w[i + 1..i + 1 + n].join(" ").trim_matches('"').to_string()).filter(|n| !n.is_empty());
                if name.is_none() { return Err(wrong("name needs a text")) }
                n + 1
            }
            x if x == pairs::EXACT => { exact = true; 1 }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        };
    }
    let r = Rod { from: from.ok_or_else(|| wrong("from is missing"))?, to: to.ok_or_else(|| wrong("to is missing"))?, out: out.ok_or_else(|| wrong("diameter is missing"))?, inner, name, exact };
    if unit(std::array::from_fn(|k| r.to[k] - r.from[k])).is_none() {
        return Err(wrong("the two points are one: it has no length"));
    }
    if r.inner.is_some_and(|d| d >= r.out) {
        return Err(wrong(&format!("inner {} is not smaller than diameter {}: no wall is left", crate::doc::short(r.inner.unwrap_or(0.0)), crate::doc::short(r.out))));
    }
    Ok(r)
}

impl Project {
    fn up_index(&self) -> usize {
        match self.up { 'x' => 0, 'y' => 1, _ => 2 }
    }

    /// `sketch ... direction|towards` and `negative hole ... direction|towards` as the lines with numbers; None: another line
    pub(super) fn aimed_form(&self, cmd: &str) -> Result<Option<(String, Vec<String>)>, String> {
        let mut first = cmd.split_whitespace();
        match (first.next(), first.next()) {
            (Some("sketch"), _) => {
                let Some(a) = aim(cmd, PLANE, None)? else { return Ok(None) };
                let [u, v] = axes(a.way, self.up_index(), self.point_level);
                let say = |x: V3| match (0..3).find(|k| x[*k] == 0.0 && *k == self.up_index()) { Some(_) => " (level)", None => "" };
                let said = format!("the axes: X {}{}, Y {}{}", text(u.map(short3)), say(u), text(v.map(short3)), say(v));
                Ok(Some((format!("{} origin {} x_axis {} y_axis {} normal {}", at_front(&a.left), text(a.at), text(u), text(v), text(a.way)) + &tail(&a.left), vec![said])))
            }
            (Some("negative"), Some("hole")) => {
                let Some(a) = aim(cmd, "negative hole diameter 5 depth 12 at 48 0 50 direction -1 0 0   or   negative hole diameter 5 at 0 0 0 towards 0 0 20 (as deep as it is to that point)", None)? else { return Ok(None) };
                let mut said = vec![];
                let mut l = a.left.join(" ");
                if !a.left.iter().any(|x| x == "depth" || x == "through") {
                    let far = a.far.ok_or("negative hole: depth <mm> or through is missing (with towards it is as deep as it is to that point)")?;
                    // (behind the diameter, before `of`)
                    let k = a.left.iter().position(|x| x == "of").unwrap_or(a.left.len());
                    let mut w = a.left.clone();
                    w.splice(k..k, [String::from("depth"), num_text(far)]);
                    l = w.join(" ");
                    said.push(format!("depth {}: to that point", crate::doc::short(far)));
                }
                // the normal of a mouth looks out of the material
                let n = a.way.map(|x| 0.0 - x);
                let (head, of) = match l.find(" of ") { Some(k) => (l[..k].to_string(), l[k..].to_string()), None => (l, String::new()) };
                Ok(Some((format!("{head} at {} normal {}{of}", text(a.at), text(n)), said)))
            }
            _ => Ok(None),
        }
    }

    pub(super) fn rod_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let r = rod(cmd)?;
        let far = { let v: V3 = std::array::from_fn(|k| r.to[k] - r.from[k]); dot(v, v).sqrt() };
        Ok((format!("cylinder from {} to {} diameter {}{}{}", text(r.from), text(r.to), num_text(r.out), r.inner.map_or(String::new(), |d| format!(" inner {}", num_text(d))), format!(" name {}", r.name.unwrap_or_else(|| String::from(if r.inner.is_some() { "Tube" } else { "Cylinder" })))), vec![format!("{} mm long", crate::doc::short(far))]))
    }

    /// a rod or a tube: a sketch at the first point, its circles, a pull to the second; both are ordinary rows after that
    pub(super) fn rod_run(&mut self, cmd: &str) -> Result<String, String> {
        let r = rod(cmd)?;
        let v: V3 = std::array::from_fn(|k| r.to[k] - r.from[k]);
        let n = unit(v).ok_or("cylinder: the two points are one")?;
        let [x, y] = axes(n, self.up_index(), false);
        let was = (self.nodes.clone(), self.part, self.open);
        let done = (|| {
            self.apply(&format!("sketch origin {} x_axis {} y_axis {} normal {}", text(r.from), text(x), text(y), text(n)))?;
            for d in std::iter::once(r.out).chain(r.inner) {
                self.apply(&format!("circle at 0 0 diameter {}", num_text(d)))?;
            }
            self.apply(&format!("extrude height {}", num_text(dot(v, v).sqrt())))
        })();
        match done {
            Ok(said) => {
                let was = self.nodes[self.part].name.clone();
                let wish = r.name.clone().unwrap_or_else(|| String::from(if r.inner.is_some() { "Tube" } else { "Cylinder" }));
                self.apply(&format!("rename row \"{was}\" to \"{wish}\"{}", if r.exact { " exact_name" } else { "" }))?;
                let name = self.nodes[self.part].name.clone();
                Ok(format!("{name}: {}", said.split_once(": ").map_or(said.as_str(), |s| s.1)))
            }
            Err(e) => {
                (self.nodes, self.part, self.open) = was;
                Err(format!("cylinder: {}", e.trim_start_matches("extrude: ")))
            }
        }
    }
}

fn short3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}
// the words of a sketch line before its plane, and its name
fn at_front(w: &[String]) -> String {
    w.iter().take_while(|x| *x != "name").cloned().collect::<Vec<_>>().join(" ")
}
fn tail(w: &[String]) -> String {
    w.iter().skip_while(|x| *x != "name").map(|x| format!(" {x}")).collect()
}

#[cfg(test)]
#[path = "pointing_tests.rs"]
mod tests;
