// THE FILE OF A PART (.cadaster-part): the lines that make one part, without the project around it. Save part writes it, Insert part
// runs its lines as `history <line>` on a new empty part.
//
//   THE LINES      the history of the part (Doc::history), and what a history alone does not say:
//                    sketch origin ..     first: the plane the part was begun on, when it is not XY
//                    precision ..         the precision of zero the part is built with, when it has one of its own
//                    cut by "Tool.1" apply at .. body ..   (fuse, common): a step with a kept body: an applied cut, a shell, a loft or a
//                                         sweep that cuts or joins (applying.rs has the words; the places are those of the part)
//                    mirror at .. normal ..   the part is its mirror image in this plane of its own; mirror off
//                    mirror join about ..   (mirror replace): a step that joins its mirror image to it
//                    place at ..          last: where the part stood
//   LIVE TOOLS     a cut, fuse or common that is not applied, a negative body and the hole of a fastener belong to other rows, and no other
//                  row is in the file: they are written as applied steps. The person is told
//   NEVER LESS     the lines are run on a scratch project before anything is written. Is the body not the same (volume, faces, box), the
//                  file is not written, and the answer says why and what to do instead
use super::applying::{live_step, pose_read, pose_words, step_line, step_of};
use super::*;
use crate::app::App;
use crate::doc::JOINED;
use crate::model::WORLD;
use cadaster_kernel as kernel;

const INSTEAD: &str = "Nothing is written. Save the whole project (save file <name>.cdf): it has every step";

/// the steps that were live and stand in the file as applied ones, in words
type Turned = Vec<String>;

impl Project {
    /// the lines that make the part of a row by itself
    pub(crate) fn part_lines(&self, row: usize) -> Result<(Vec<String>, Turned), String> {
        let i = self.owner(row);
        let d = self.doc_at(i).ok_or("it is no part")?;
        let (mut v, mut turned, mut kept) = (vec![], vec![], 0);
        let f = d.first_frame();
        if f != WORLD {
            v.push(format!("sketch {}", crate::pairs::frame_text(&[f.o, f.u, f.v, f.n].iter().flatten().map(|x| format!("{x}")).collect::<Vec<_>>())));
        }
        if d.with.zero != kernel::numbers::ZERO {
            v.push(format!("precision {}", d.with.zero));
        }
        for l in d.history() {
            v.push(match d.joined_step(l) {
                Some((how, name, body, loose, places, bore)) => {
                    kept += 1;
                    step_line(how, name, body, loose, places, bore)
                }
                None if l.starts_with(JOINED) => return Err(format!("the step \"{l}\" is not there any more")),
                None => l.clone(),
            });
        }
        // (a full file of a version before this one: its parts do not say where these steps stand among the others)
        if kept < d.joined_count() {
            return Err(String::from("an older version made this project file with its bodies, and its applied cuts, fuses and shells cannot be put in order: save the project as .cdf, open that and save the part again"));
        }
        turned.extend(d.combined.iter().map(|c| format!("\"{}\"", c.1)));
        v.extend(self.live_lines(i)?);
        for (k, (frame, line)) in d.drill_sketches().into_iter().enumerate() {
            v.push(live_step(&format!("Hole of a fastener.{}", k + 1), frame, &line)?);
            if k == 0 {
                turned.push(String::from("the holes of fasteners"));
            }
        }
        v.extend(self.words_of(row).lines());
        v.extend(self.hinge_of(row).map(|h| format!("hinge {}", h.words())));
        let pose = self.pose_of(row);
        if pose != (ID, [0.0; 3]) {
            v.push(format!("place {}", pose_words(&pose)));
        }
        Ok((v, turned))
    }

    /// a line of the file of a part that no sketch and no body alone understands; None: another line
    pub(super) fn history_step(&mut self, line: &str) -> Option<Result<String, String>> {
        let i = self.part;
        let (word, rest) = line.split_once(' ')?;
        let empty = self.empty_part().is_some();
        Some(match word {
            "sketch" if empty && rest.starts_with("origin ") => self.begun_on(rest),
            "precision" => rest.trim().parse::<f64>().map_err(|_| format!("precision: {rest} is no length")).and_then(|z| crate::built_with::allowed(z).map(|_| z)).and_then(|z| self.part_doc_mut().take_zero(z)).map(|_| String::from("precision of zero")),
            "hinge" => super::hinge_read(rest).map(|h| {
                self.nodes[i].hinge = Some(h);
                String::from("hinges")
            }),
            "mirror" if super::mirror_join::is_mirror(line) => {
                if self.replaying {
                    self.settle();
                }
                super::mirror_join::of_history(rest).and_then(|(at, n, keep)| self.part_doc_mut().image_step(at, n, keep)).map(|_| String::from("joined with its mirror image"))
            }
            "mirror" => match rest.trim() {
                "off" => Ok(None),
                at => pose_plane(at).map(Some),
            }.and_then(|p| self.part_doc_mut().set_mirror(p)).map(|_| String::from("mirrored")),
            "place" => pose_read(rest).map(|p| {
                (self.nodes[i].turn, self.nodes[i].shift) = p;
                String::from("placed")
            }),
            "cut" | "fuse" | "common" if is_applied(line) => {
                if self.replaying {
                    self.settle();
                }
                step_of(line).and_then(|s| self.part_doc_mut().join_steps(vec![s])).map(|_| String::from("a step with a kept body"))
            }
            _ => return None,
        })
    }

    // the plane an empty part is begun on
    fn begun_on(&mut self, rest: &str) -> Result<String, String> {
        let n: Vec<f64> = crate::pairs::tokens(rest).iter().filter_map(|w| w.parse().ok()).collect();
        let [ox, oy, oz, ux, uy, uz, vx, vy, vz, nx, ny, nz] = n[..] else { return Err(String::from("sketch: 12 numbers: origin, x_axis, y_axis, normal")) };
        let f = Frame { o: [ox, oy, oz], u: [ux, uy, uz], v: [vx, vy, vz], n: [nx, ny, nz] };
        let word = ["xy", "xz", "yz"].iter().filter_map(|w| world_plane(w, self.up)).find(|p| p.0 == f).map_or("a plane of its own", |p| p.1);
        self.part_doc_mut().begin_on(f, word);
        Ok(format!("begun on {word}"))
    }

    // makes the part of these lines in an empty project and compares it with the row
    fn part_proved(&self, row: usize, lines: &[String]) -> Result<(), String> {
        let mut p = Project::new();
        p.take_program(self);
        p.up = self.up;
        p.quality = self.doc_at(row).map_or(p.quality, |d| d.quality);
        p.run("part name \"Part\"")?;
        for l in lines {
            p.run(&format!("history {l}")).map_err(|e| format!("\"{}\" cannot be done again by itself: {e}", said_short(l)))?;
        }
        p.settle();
        let of = |p: &Project, i: usize| p.placed.get(i).and_then(|b| b.as_ref()).map(|b| (b.volume, b.faces));
        let (Some(a), Some(b)) = (of(self, row), of(&p, p.part)) else { return Err(String::from("its lines alone make no body")) };
        let near = |x: f64, y: f64, by: f64| (x - y).abs() <= by;
        if a.1 != b.1 || !near(a.0, b.0, num!(relative.result_check.model_tilted_step) * a.0.abs()) {
            return Err(format!("its steps alone make a body of {:.3} mm3 with {} faces, and the part has {:.3} mm3 and {}", b.0, b.1, a.0, a.1));
        }
        // the box in space, exact (a free surface is followed as far as `off` says)
        let reach = |p: &Project, i: usize| -> Result<([[f64; 3]; 2], f64), String> {
            let ((t, s), (b, _)) = (p.pose_of(i), p.finished(i)?);
            let at = |k: usize| [t[0][k], t[1][k], t[2][k]];
            let b = kernel::placed_any(&b, s, at(0), at(1), at(2)).map_err(|e| String::from(crate::model::why(e)))?;
            kernel::extent(&b)
        };
        let ((had, off), (has, more)) = (reach(self, row)?, reach(&p, p.part)?);
        let by = num!(length.contact.boolean) + 2.0 * (off + more);
        if had.iter().flatten().zip(has.iter().flatten()).any(|(x, y)| !near(*x, *y, by)) {
            return Err(String::from("its steps alone make it in another place or turned another way"));
        }
        Ok(())
    }

    /// the text of the file of a part, and what is to be said beside it; refused when the lines do not make the same body
    pub(crate) fn part_text(&self, row: usize) -> Result<(String, String), String> {
        let name = self.nodes.get(row).map_or(String::new(), |n| n.name.clone());
        let no = |e: String| format!("{name} is not saved as a part: {e}. {INSTEAD}");
        let d = self.doc_at(row).ok_or_else(|| no(String::from("it is no part")))?;
        if d.part.is_none() {
            return Err(format!("{name} has no body yet: there is nothing to save"));
        }
        if let Some(why) = begins_otherwise(d) {
            return Err(no(why));
        }
        if let Some(e) = d.drill_problem.as_ref() {
            return Err(no(format!("a cut or a fuse of it cannot be made now ({e})")));
        }
        let (lines, turned) = self.part_lines(row).map_err(no)?;
        self.part_proved(row, &lines).map_err(no)?;
        let mut said = format!("{} lines, checked: they make the same body", lines.len());
        if !turned.is_empty() {
            said += &format!("; kept as applied steps, for no other row is in the file: {}", turned.join(", "));
        }
        if let Some(s) = &d.standard {
            said += &format!("; that it is {s} is not in the file: it comes back as an ordinary part");
        }
        Ok((format!("# CADaster part {}: the commands that make it\n{}\n", d.name, lines.join("\n")), said))
    }
}

// a part that does not begin with a sketch: what the file of a part cannot say, and what to do instead
fn begins_otherwise(d: &crate::doc::Doc) -> Option<String> {
    let from = d.read.as_ref().map(|r| r.file.clone());
    Some(match from.as_deref() {
        _ if d.vase.is_some() => String::from("it is a vase, whose first step is no sketch (vase.list says the line that makes it again)"),
        _ if d.gear.is_some() => String::from("it is a gear, whose first step is no sketch (gears.list says the line that makes it again)"),
        Some(f) if f.starts_with("loft ") || f.starts_with("sweep ") => format!("its first step is a {f}, and the sketches of it are rows of the project"),
        Some(f) if f.starts_with("recognised ") => String::from("it was made of a mesh"),
        Some(_) => String::from("it was read from a STEP file (Save STEP writes its body)"),
        None if d.missing.is_some() => String::from("its STEP file cannot be read now"),
        None if d.body_count() > 1 => format!("it has {} bodies (a bearing with its balls)", d.body_count()),
        None => return None,
    })
}

// the mirror plane: a point and a normal of any length
fn pose_plane(words: &str) -> Result<([f64; 3], [f64; 3]), String> {
    let n: Vec<f64> = crate::pairs::tokens(words).iter().filter_map(|w| w.parse().ok()).collect();
    match n[..] {
        [x, y, z, a, b, c] => Ok(([x, y, z], [a, b, c])),
        _ => Err(String::from("mirror: a point and a normal: at x y z normal x y z")),
    }
}

fn said_short(line: &str) -> String {
    let words = line.split(" body ").next().unwrap_or(line);
    if words.chars().count() > 90 { format!("{} ...", words.chars().take(90).collect::<String>()) } else { words.to_string() }
}

impl App {
    /// Save part: the active part into this file
    pub(crate) fn write_part(&mut self, path: &std::path::Path) {
        self.note = match self.project.part_text(self.project.part) {
            Err(e) => format!("! {e}"),
            Ok((text, said)) => match crate::keeping::write(path, text) {
                Ok(()) => format!("saved {} (File > Insert part brings it back): {said}", path.display()),
                Err(e) => format!("! not saved: {e}"),
            },
        };
        if !self.note.starts_with('!') {
            let active = self.project.part;
            crate::recent::used(self, path, active);
        }
    }

    /// a saved part comes in as a new part
    pub(crate) fn insert_part_file(&mut self, path: &std::path::Path, item: &str) {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                // in quotes (the name may have blanks), in letters a command can hold
                let name = crate::stepin::ascii(item.trim_end_matches(".cadaster-part"));
                let first = self.rows_that_stay();
                if self.run(&format!("part name \"{name}\"")) {
                    // the part is made from its history: no sketch objects come with it
                    let lines: Vec<String> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| format!("history {l}")).collect();
                    // a file that is read, not typed: an add-on that is off does not matter
                    let bad = lines.iter().find(|l| !self.run_quiet(l)).cloned();
                    self.keep();
                    self.mode = crate::app::Mode::Model;
                    self.tool(crate::app::Tool::Select);
                    self.note = match bad {
                        Some(l) => format!("! {item}: stopped at \"{}\": {}", said_short(&l), self.note.trim_start_matches("! ")),
                        None => format!("{item} inserted as a new part, added to the project: {} lines of its history", lines.len()),
                    };
                    if !self.note.starts_with('!') {
                        crate::recent::used(self, path, first);
                    }
                }
            }
            Err(e) => self.note = format!("! {item}: {e}"),
        }
    }
}

#[cfg(test)]
#[path = "part_file_tests.rs"]
mod tests;
