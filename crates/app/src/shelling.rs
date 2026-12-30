// `shell thickness 2 open near 10 10 40 ...`: a part becomes hollow. The wall goes inwards from its faces or outwards; the open faces
// stay without a wall. The other skin of the wall is a body of its own (kernel offset_body.rs); it is cut out of the part as a step that
// keeps the finished body (inwards), or joined to it and the part as it was cut out of that (outwards).
use super::*;
use crate::deleting::FacePick;
use crate::pairs::{self, Norm};
use cadaster_kernel::{self as kernel, FaceId};

const EXAMPLE: &str = "shell thickness 2 open near 10 10 40   or   shell row \"Box.1\" thickness 1.5 open face 3 open face 5 side out   (the part becomes hollow; open: a face without a wall, by its number or the place nearest to it in the coordinates of the part; no open: closed all round; side in: the outside stays, side out: the inside stays)";

fn wrong(why: &str) -> String {
    format!("shell: {why}. It is: {EXAMPLE}")
}

pub(crate) fn is_shell(cmd: &str) -> bool {
    cmd.split_whitespace().next() == Some("shell")
}

/// such a line in the pair form: it goes through as it is, `Project::shell_form` writes it out
pub(crate) fn line(cmd: &str) -> Norm {
    Norm { canon: cmd.trim().to_string(), pos: cmd.trim().to_string(), defaults: vec![] }
}

#[derive(Default)]
struct Ask {
    row: Option<String>,
    thick: Option<f64>,
    open: Vec<FacePick>,
    out: Option<bool>,
}

fn ask(cmd: &str) -> Result<Ask, String> {
    let w = pairs::tokens(cmd);
    let number = |i: usize| w.get(i).and_then(|x| x.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite());
    let (mut a, mut i) = (Ask::default(), 1);
    while let Some(word) = w.get(i) {
        i += 1;
        let next = w.get(i).map(String::as_str).unwrap_or("");
        match word.as_str() {
            "row" if !next.is_empty() => a.row = Some(next.trim_matches('"').to_string()),
            "thickness" => a.thick = Some(number(i).filter(|v| *v > 0.0).ok_or_else(|| wrong("thickness needs a size in mm above 0"))?),
            "side" => a.out = Some(match next { "in" => false, "out" => true, _ => return Err(wrong("side is in or out")) }),
            "open" if matches!(next, "face" | "near") => continue,
            "face" => {
                a.open.push(FacePick::Id(next.parse().map_err(|_| wrong("open face needs the number of a face"))?, None));
                // (the panel writes the row behind the number)
                if let Some(n) = w.get(i + 1).filter(|x| x.starts_with('"')) {
                    a.row.get_or_insert(n.trim_matches('"').to_string());
                    i += 1;
                }
            }
            "near" => {
                let p = [number(i), number(i + 1), number(i + 2)].map(|v| v.unwrap_or(f64::NAN));
                if p.iter().any(|v| v.is_nan()) {
                    return Err(wrong("open near needs a point: x y z"));
                }
                a.open.push(FacePick::Near(p));
                i += 2;
            }
            x => return Err(wrong(&format!("{x} is not understood here"))),
        }
        i += 1;
    }
    Ok(a)
}

impl Project {
    pub(super) fn shell_form(&self, cmd: &str) -> Result<(String, Vec<String>), String> {
        let a = ask(cmd)?;
        let (i, _) = self.made_onto("shell", a.row.as_deref(), 'c').map_err(|e| e.replace("to add to or to cut", "to make hollow").replace("cut changes a part that has one", "a part that has one is made hollow"))?;
        let t = a.thick.ok_or_else(|| wrong("the thickness is missing"))?;
        let mut said = vec![];
        let out = a.out.unwrap_or(self.shell_out);
        if a.out.is_none() {
            said.push(format!("side {}", if out { "out" } else { "in" }));
        }
        if a.open.is_empty() {
            said.push(String::from("no face open: closed all round"));
        }
        let open: String = a.open.iter().map(|p| match p {
            FacePick::Id(f, _) => format!(" open face {f}"),
            FacePick::Near(p) => format!(" open near {}", p.map(|v| format!("{}", v + 0.0)).join(" ")),
            _ => String::new(),
        }).collect();
        Ok((format!("shell row \"{}\" thickness {t}{open} side {}", self.nodes[i].name, if out { "out" } else { "in" }), said))
    }

    /// what `shell ...` would make of the places of its part; nothing of the project changes
    pub(crate) fn shell_would(&mut self, cmd: &str) -> Result<Vec<(usize, crate::model::Part)>, String> {
        let row = ask(&self.shell_form(cmd)?.0)?.row.unwrap_or_default();
        let model = self.owner(self.find(&row).map_err(|e| format!("shell: {e}"))?);
        let was = self.was();
        let done = self.shell_run(cmd);
        self.settle();
        let made = done.map(|_| (0..self.nodes.len()).filter(|&r| self.is_place(r) && self.owner(r) == model).filter_map(|r| Some((r, self.placed.get(r)?.clone()?))).collect());
        self.put_back(was);
        made
    }

    pub(super) fn shell_run(&mut self, cmd: &str) -> Result<String, String> {
        if self.replaying {
            self.settle();
        }
        let a = ask(&self.shell_form(cmd)?.0)?;
        let (row, t, out) = (a.row.clone().unwrap_or_default(), a.thick.unwrap_or(0.0), a.out == Some(true));
        let i = self.find(&row).map_err(|e| format!("shell: {e}"))?;
        let (body, _) = self.finished(i).map_err(|e| format!("shell: {e}"))?;
        let mut open: Vec<FaceId> = vec![];
        for p in &a.open {
            let f = FaceId(crate::deleting::find(&body, &crate::model::WORLD, p).map_err(|e| format!("shell: {e}"))?);
            if !open.contains(&f) {
                open.push(f);
            }
        }
        let skin = kernel::shell_skin(&body, &open, t, out).map_err(|e| format!("shell: {}", e.text))?;
        let gone = if skin.gone.is_empty() { String::new() } else { format!("; {} small face{} of the part vanish{} on the other side of the wall", skin.gone.len(), if skin.gone.len() == 1 { "" } else { "s" }, if skin.gone.len() == 1 { "es" } else { "" }) };
        let what = format!("wall of {} mm {}", crate::doc::short(t), if out { "outwards" } else { "inwards" });
        let (tool, was) = (skin.body, self.was());
        let open_sketch = self.open;
        let done = if out {
            self.made_goes("shell", &what, "", Some((Some(row.clone()), 'f')), &|_, _| Ok((tool.clone(), String::from("the outside"))))
                .and_then(|_| self.made_goes("shell", &what, "", Some((Some(row.clone()), 'c')), &|_, _| Ok((body.clone(), String::from("the part as it was")))))
        } else {
            self.made_goes("shell", &what, "", Some((Some(row.clone()), 'c')), &|_, _| Ok((tool.clone(), String::from("the inside"))))
        };
        match done {
            Ok(_) => {
                self.open = open_sketch;
                let now = self.doc_at(self.owner(i)).and_then(|d| d.part.as_ref()).map_or(String::new(), |p| format!("{:.3} mm3, {} faces", p.volume, p.faces));
                Ok(format!("{}: hollow, {what}, {} open: {now}{gone}", self.nodes[i].name, match open.len() { 0 => String::from("no face"), 1 => String::from("1 face"), n => format!("{n} faces") }))
            }
            Err(e) => {
                self.put_back(was);
                Err(e)
            }
        }
    }
}

#[cfg(test)]
#[path = "shelling_tests.rs"]
mod tests;
