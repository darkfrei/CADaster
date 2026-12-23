// the panel of the Fillet button: the radius, and the edges of the active part to tick (their
// number, length and faces). The ticked ones are drawn over the picture. Nothing here changes the
// model: OK (Enter) sends ONE text command (fillet ..., doc_fillet.rs), Esc cancels. The same panel
// opens for a fillet that is there already (right click on the part: Change step): it lists the
// edges of the body before that step. A click on an edge in the view ticks it too: the program
// finds the edge under the mouse for Measure, the panel only asks it. Smooth edges are left out. Edges that run
// on into each other are ticked together (each keeps its row, which says how many go with it); the command names
// one of them, the fillet takes the others along.
use crate::app::{App, Mode, Sel, Tool};
use crate::doc::short;
use crate::fillet::EdgeRow;
use crate::panels::{self, Panel, WIDE};
use crate::view::{Canvas, CHAR_W};

/// the key of the button (it has no letter)
pub(crate) const KEY: char = '\u{e007}';
const LINE: f64 = 18.0;
/// where the first edge stands under the top of the panel
const HEAD: f64 = 82.0;

/// the state while the panel is open
#[derive(Clone, Debug)]
pub(crate) struct Filleting {
    /// the row of the part
    pub node: usize,
    /// the step that is changed (from 1); None: a new fillet
    pub step: Option<usize>,
    pub typed: String,
    /// the radius is the one the panel opened with: the first digit replaces it
    fresh: bool,
    /// the edges that can take a fillet
    pub rows: Vec<EdgeRow>,
    pub on: Vec<u32>,
    /// what was ticked when the panel opened: only a change is written into the command
    was: Vec<u32>,
    /// the first edge that is shown (the wheel scrolls)
    pub scroll: usize,
}

/// what the slot of the tool panel (panels.rs) needs to know
pub(crate) static PANEL: Panel = Panel {
    name: "fillet",
    opens: |_, c| c == KEY,
    open: |app, _| app.fillet_open(None),
    title: |_| Some((String::from("Fillet"), "fillet")),
    tall: |app| Some(app.fillet_size().1),
    accept: App::fillet_ok,
    cancel: App::fillet_cancel,
    key: App::fillet_key,
    press: App::fillet_press,
    moved: |app, sx, sy| {
        let on = panels::over(app, sx, sy);
        if on {
            (app.hover, app.hover_edge, app.hover_sel) = (None, None, Sel::None);
        }
        on
    },
    wheel: App::fillet_wheel,
    paint: App::fillet_paint,
    // the edges of the list belong to the body before this command
    ran: |app, cmd| {
        if !matches!(cmd.split_whitespace().next(), Some("edges" | "list" | "regions" | "angle")) {
            app.panel.shut();
        }
    },
    ..Panel::NONE
};

/// what lies under a point of the panel
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Spot {
    Row(usize),
    /// the button Remove (a fillet that is there already)
    Remove,
    Panel,
}

impl App {
    pub(crate) fn rounding(&self) -> Option<&Filleting> {
        self.panel.get()
    }

    fn rounding_mut(&mut self) -> Option<&mut Filleting> {
        self.panel.get_mut()
    }

    /// opens the panel for the active part; `step`: the fillet step to change (from 1)
    pub(crate) fn fillet_open(&mut self, step: Option<usize>) {
        // a preview of another panel goes first: the edges are those of the written body
        panels::leave(self);
        let node = self.project.part;
        let edges = match self.project.has_part() && self.part_doc().part.is_some() {
            true => self.project.guard("fillet radius 1 edge 0").and_then(|_| self.part_doc().edge_rows(step)),
            false => Err(String::from("fillet: no part with a body is active (activate row <part>, or pull a sketch first)")),
        };
        let rows = match edges {
            Ok(r) => r.into_iter().filter(|r| r.outer.is_some()).collect::<Vec<_>>(),
            Err(e) => {
                self.note = format!("! {e}");
                return;
            }
        };
        if rows.is_empty() {
            self.note = String::from("! fillet: no edge of this part can take a fillet (all its edges are smooth, or lie on a screw face)");
            return;
        }
        let had = step.and_then(|n| self.part_doc().fillet_of(n));
        let radius = had.as_ref().map(|h| h.0).or(self.part_doc().fillet_last()).unwrap_or(2.0);
        let on = had.map(|h| h.1).unwrap_or_default();
        (self.mode, self.menu) = (Mode::Model, None);
        self.tool(Tool::Select);
        panels::open(self, &PANEL, Filleting { node, step, typed: short(radius), fresh: true, rows, was: on.clone(), on, scroll: 0 });
        self.note = String::from("fillet: tick edges in the panel or click them in the view, type the radius; Enter accepts, Esc cancels");
    }

    /// the one command the panel stands for
    pub(crate) fn fillet_command(&self) -> Result<String, String> {
        let f = self.rounding().ok_or("no fillet panel is open")?;
        let radius = f.typed.replace(',', ".").parse::<f64>().ok().filter(|r| *r > 0.0).ok_or("fillet: type a radius in mm above 0")?;
        if f.on.is_empty() {
            return Err(String::from("fillet: tick at least one edge"));
        }
        // one edge names its whole chain (all of it is ticked)
        let first = |e: &&u32| f.rows.iter().find(|r| r.id == **e).is_none_or(|r| f.on.iter().find(|o| r.chain.contains(o)).is_none_or(|o| o == *e));
        let edges: String = f.on.iter().filter(first).map(|e| format!(" edge {e}")).collect();
        Ok(match f.step {
            None => format!("fillet radius {radius}{edges}"),
            Some(n) if f.on == f.was => format!("fillet change step {n} radius {radius}"),
            Some(n) => format!("fillet change step {n} radius {radius}{edges}"),
        })
    }

    fn fillet_ok(&mut self) {
        match self.fillet_command() {
            // carried out: the panel closes (`ran`); refused: it stays, the note says what to change
            Ok(cmd) => {
                self.run(&cmd);
            }
            Err(e) => self.note = format!("! {e}"),
        }
    }

    /// the button Remove: the fillet that is changed goes, by its own command
    fn fillet_remove(&mut self) {
        if let Some(n) = self.rounding().and_then(|f| f.step) {
            self.run(&format!("fillet remove step {n}"));
        }
    }

    fn fillet_cancel(&mut self) {
        self.panel.shut();
        self.note = String::from("fillet: cancelled");
    }

    /// how many edges fit, and the height of the panel
    fn fillet_size(&self) -> (usize, f64) {
        let n = self.rounding().map_or(0, |f| f.rows.len());
        let room = ((self.size.1 as f64 - self.bar_h() - 60.0 - HEAD - 8.0) / LINE).floor().max(3.0) as usize;
        let vis = n.min(room);
        (vis, HEAD + vis as f64 * LINE + 8.0)
    }

    /// the button Remove: x, y, width, height
    pub(crate) fn fillet_remove_box(x: f64, y: f64) -> (f64, f64, f64, f64) {
        (x + 180.0, y + 56.0, 60.0, 22.0)
    }

    pub(crate) fn fillet_spot(&self, sx: f64, sy: f64) -> Option<Spot> {
        let f = self.rounding()?;
        let (x, y) = panels::corner(self);
        if !panels::over(self, sx, sy) {
            return None;
        }
        let r = Self::fillet_remove_box(x, y);
        if f.step.is_some() && sx >= r.0 && sx < r.0 + r.2 && sy >= r.1 && sy < r.1 + r.3 {
            return Some(Spot::Remove);
        }
        let vis = self.fillet_size().0;
        let k = ((sy - y - HEAD) / LINE).floor();
        Some(match k >= 0.0 && (k as usize) < vis {
            true => Spot::Row(f.scroll + k as usize),
            false => Spot::Panel,
        })
    }

    fn fillet_tick(&mut self, id: u32) {
        let Some(f) = self.rounding_mut() else { return };
        let row = f.rows.iter().find(|r| r.id == id);
        let words = row.map(EdgeRow::text).unwrap_or_default();
        // the edge first, then those that go with it
        let mut all = vec![id];
        all.extend(row.iter().flat_map(|r| &r.chain).filter(|e| **e != id));
        let had = f.on.contains(&id);
        f.on.retain(|e| !all.contains(e));
        if !had {
            f.on.extend(all);
        }
        self.note = format!("{} {words}", if had { "-" } else { "+" });
    }

    /// a click: the panel, or an edge of the part in the view. true: used
    fn fillet_press(&mut self, sx: f64, sy: f64) -> bool {
        match self.fillet_spot(sx, sy) {
            Some(Spot::Remove) => self.fillet_remove(),
            Some(Spot::Row(k)) => {
                if let Some(id) = self.rounding().and_then(|f| f.rows.get(k)).map(|r| r.id) {
                    self.fillet_tick(id);
                }
            }
            Some(Spot::Panel) => {}
            None => {
                if sy < self.bar_h() || sx < self.tree_w() {
                    return false;
                }
                match self.fillet_under() {
                    Some(id) => self.fillet_tick(id),
                    None => return false,
                }
            }
        }
        true
    }

    // the edge of the list that lies under the mouse in the view (hover_edge is what Measure takes)
    fn fillet_under(&self) -> Option<u32> {
        let (f, (node, e)) = (self.rounding()?, self.hover_edge?);
        if node != f.node {
            return None;
        }
        let p = self.part_of(node)?;
        // the picture is made of short straight pieces: their ends lie on the edge
        let (t, s) = self.project.pose_of(node);
        let back = crate::project::back(&t);
        let line: Vec<[f64; 3]> = p.edges.get(e)?.iter().map(|&i| {
            let q = p.points[i as usize];
            crate::project::apply(&back, [q[0] - s[0], q[1] - s[1], q[2] - s[2]])
        }).collect();
        let (a, b) = (*line.first()?, *line.last()?);
        let half = [0, 1, 2].map(|i| (a[i] + b[i]) / 2.0);
        let mid = if line.len() > 2 { line[line.len() / 2] } else { half };
        f.rows.iter().filter(|r| [a, b, mid].iter().all(|q| r.away(*q) < 1e-2)).map(|r| r.id).next()
    }

    /// a key while the panel is open. true: used
    fn fillet_key(&mut self, c: char) -> bool {
        let Some(f) = self.rounding_mut() else { return false };
        match c {
            '0'..='9' | '.' | ',' => {
                if std::mem::take(&mut f.fresh) {
                    f.typed.clear();
                }
                f.typed.push(if c == ',' { '.' } else { c });
            }
            '\x08' => {
                f.fresh = false;
                f.typed.pop();
            }
            '\t' => {}
            // the button once more
            KEY => self.fillet_cancel(),
            '\n' | '\x1b' => return false,
            // keys that only change the view leave the panel alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' => return false,
            _ => {
                self.panel.shut();
                return false;
            }
        }
        true
    }

    /// the wheel over the panel scrolls the edges. true: used
    fn fillet_wheel(&mut self, notches: f64) -> bool {
        if self.fillet_spot(self.mouse.0, self.mouse.1).is_none() {
            return false;
        }
        let (vis, _) = self.fillet_size();
        if let Some(f) = self.rounding_mut() {
            f.scroll = (f.scroll as f64 - notches * 3.0).clamp(0.0, f.rows.len().saturating_sub(vis) as f64) as usize;
        }
        true
    }

    /// the ticked edges over the picture, and the panel
    fn fillet_paint(&self, c: &mut Canvas) {
        let Some(f) = self.rounding() else { return };
        let (w, h) = self.size;
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        let (t, s) = self.project.pose_of(f.node);
        let hover = match self.fillet_spot(self.mouse.0, self.mouse.1) {
            Some(Spot::Row(k)) => Some(k),
            _ => None,
        };
        c.bold = 2.0;
        // the row under the mouse shows all the edges it ticks
        let with = |r: &EdgeRow| hover.and_then(|h| f.rows.get(h)).is_some_and(|h| h.id == r.id || h.chain.contains(&r.id));
        for r in &f.rows {
            let color = match (with(r), f.on.contains(&r.id)) {
                (true, _) => col("hover_edge"),
                (false, true) => col("selected"),
                _ => continue,
            };
            let seen: Vec<[f64; 3]> = r.points.iter().map(|p| {
                let q = crate::project::apply(&t, *p);
                self.view.at(&[0, 1, 2].map(|i| q[i] + s[i]), w, h)
            }).collect();
            for l in seen.windows(2) {
                c.line(l[0], l[1], color, None, false);
            }
        }
        c.bold = 0.0;
        let (x, y) = panels::corner(self);
        let (vis, ph) = self.fillet_size();
        c.rect(x - 1.0, y - 1.0, WIDE, ph, col("highlight"));
        c.rect(x, y, WIDE - 2.0, ph - 2.0, col("panel"));
        self.head_paint(c, x, y, WIDE - 2.0, &f.step.map_or(String::from("Fillet"), |n| format!("Fillet, step {n}")));
        c.letters(x as isize + 10, y as isize + 34, "Radius", col("text"));
        self.field_mark(c, x + 70.0, y + 30.0, 100.0, 22.0);
        c.letters(x as isize + 78, y as isize + 34, &format!("{}_", f.typed), col("text"));
        c.letters(x as isize + 178, y as isize + 34, "mm", col("text_dim"));
        c.letters(x as isize + 10, y as isize + 60, &format!("{} of {}{} ticked", f.on.len(), f.rows.len(), if f.step.is_some() { "" } else { " edges" }), col("text_dim"));
        if f.step.is_some() {
            let (bx, by, bw, bh) = Self::fillet_remove_box(x, y);
            c.rect(bx, by, bw, bh, col("button"));
            c.letters(bx as isize + 6, by as isize + 3, "Remove", col("text"));
        }
        let bar = f.rows.len() > vis;
        let most = ((WIDE - 34.0 - if bar { 10.0 } else { 0.0 }) as usize) / CHAR_W;
        for (i, (k, r)) in f.rows.iter().enumerate().skip(f.scroll).take(vis).enumerate() {
            let ry = y + HEAD + i as f64 * LINE;
            let on = f.on.contains(&r.id);
            if hover == Some(k) {
                c.rect(x + 2.0, ry - 1.0, WIDE - 6.0, LINE, col("button"));
            }
            c.rect(x + 8.0, ry + 2.0, 12.0, 12.0, col("text_dim"));
            c.rect(x + 9.0, ry + 3.0, 10.0, 10.0, col("text_box"));
            if on {
                c.rect(x + 11.0, ry + 5.0, 6.0, 6.0, col("selected"));
            }
            // "7: 40  1 top / 1 side 0"; a circle by its diameter, an arc by its radius, the kind of the others;
            // "7 +3:" three more edges go with it
            let size = match (r.kind, r.round) {
                ("circle", Some((_, q))) => format!("D{}", short(q * 2.0)),
                ("arc", Some((_, q))) => format!("arc R{}", short(q)),
                ("line", _) => short(r.length),
                (kind, _) => format!("{kind} {}", short(r.length)),
            };
            let more = if r.chain.is_empty() { String::new() } else { format!(" +{}", r.chain.len() - 1) };
            let text = format!("{}{more}: {size}  {} / {}", r.id, r.faces[0], r.faces[1]);
            c.letters(x as isize + 26, ry as isize, &text.chars().take(most).collect::<String>(), col("text"));
        }
        if bar {
            let (top, len, all) = (y + HEAD, LINE * vis as f64, f.rows.len() as f64);
            c.rect(x + WIDE - 10.0, top, 5.0, len, col("tab_strip"));
            c.rect(x + WIDE - 10.0, top + len * f.scroll as f64 / all, 5.0, (len * vis as f64 / all).max(8.0), col("highlight"));
        }
    }
}
