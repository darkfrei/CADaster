// the window flow of Sheet > From block: the person clicks the base face of a block, then the
// faces that stay open (a second click closes one again). A panel at the usual place lists
// base, open faces, who carries the lid, and the bends and seams the program proposes; the
// edges of the block are drawn in the colour of what they become. Nothing here changes the
// model: OK (Enter) sends ONE text command (sheet.box ..., boxwrap.rs), Esc cancels. Faces
// are named the way the block was made (bottom, top, side N), in any pose of the block.

use crate::addons::sheet::boxwrap::{self, Face, Lid};
use crate::app::{App, Mode, Tool};
use crate::view::CHAR_W;

/// the state while the person picks faces
#[derive(Clone, Debug, PartialEq)]
pub struct Boxing {
    /// the row of the block and its base face
    pub node: Option<usize>,
    pub base: Option<Face>,
    pub open: Vec<Face>,
    pub lid: Lid,
    /// the first line of the text of the proposal that is shown (the wheel scrolls it)
    pub scroll: usize,
}

impl App {
    /// the face of a block under the screen point: the row and the face (bottom, top, side N),
    /// found in the coordinates of the part whatever its pose
    fn box_face_at(&self, sx: f64, sy: f64) -> Option<(usize, Face)> {
        let (node, tri) = self.box_pick(sx, sy)?;
        let part = self.part_of(node)?;
        let n = part.normals.get(tri)?[0].map(f64::from);
        let t = part.triangles.get(tri)?;
        let mid = [0, 1, 2].map(|k| t.iter().map(|&i| part.points[i as usize][k]).sum::<f64>() / 3.0);
        let b = boxwrap::block_of(&self.project, node).ok()?;
        let back = crate::project::back(&b.turn);
        let q = crate::project::apply(&back, [mid[0] - b.shift[0], mid[1] - b.shift[1], mid[2] - b.shift[2]]);
        Some((node, b.face_at(q, crate::project::apply(&back, n))?))
    }

    fn box_pick(&self, sx: f64, sy: f64) -> Option<(usize, usize)> {
        if sy < self.bar_h() || sx < self.tree_w() || self.box_in_panel(sx, sy) {
            return None;
        }
        self.pick_body_pub(sx, sy)
    }

    /// Sheet > From block
    pub(crate) fn box_start(&mut self) {
        if self.pull.is_some() {
            self.key('\x1b');
        }
        if self.flange.is_some() {
            self.flange_end();
        }
        self.mode = Mode::Model;
        self.tool = Tool::Select;
        self.boxing = Some(Boxing { node: None, base: None, open: vec![], lid: Lid::Auto, scroll: 0 });
        self.note = String::from("from block: click the base face of a block (the plate of the sheet); Esc ends");
    }

    /// the proposal for the faces picked so far
    fn box_proposal(&self) -> Option<Result<(boxwrap::Input, boxwrap::Proposal), String>> {
        let b = self.boxing.as_ref()?;
        let (node, base) = (b.node?, b.base?);
        let s = self.sheet_of_pub();
        Some(boxwrap::block_of(&self.project, node).and_then(|block| {
            let inp = boxwrap::Input { block, base, open: b.open.clone(), t: s.t, r: s.r, k: s.k, gap: 0.2, lid: b.lid };
            boxwrap::propose(&inp).map(|p| (inp, p))
        }))
    }

    /// the one command the panel stands for
    pub(crate) fn box_command(&self) -> Option<String> {
        let b = self.boxing.as_ref()?;
        let (node, base) = (b.node?, b.base?);
        let mut cmd = format!("sheet.box part {} base {}", self.project.name_of(node), base.word());
        for f in &b.open {
            cmd += &format!(" open {}", f.word());
        }
        match b.lid {
            Lid::Auto => {}
            Lid::On(f) => cmd += &format!(" lid {}", f.word()),
            Lid::Split => cmd += " lid split",
            Lid::None => cmd += " lid none",
        }
        Some(cmd)
    }

    fn box_ok(&mut self) {
        let Some(cmd) = self.box_command() else {
            self.note = String::from("! from block: click the base face of a block first");
            return;
        };
        if self.run(&cmd) {
            self.boxing = None;
        }
    }

    // the lid choices in turn: the program's, each wall, split, none
    fn box_next_lid(&mut self) {
        let walls: Vec<Face> = match self.box_proposal() {
            Some(Ok((_, p))) if p.rect => p.sides.iter().copied().filter(|f| p.walls.iter().any(|w| w.face == *f)).collect(),
            _ => vec![],
        };
        let Some(b) = &mut self.boxing else { return };
        // a lid on a wall or split: rectangular outlines only
        let mut order = vec![Lid::Auto];
        if !walls.is_empty() {
            order.push(Lid::Split);
        }
        order.extend(walls.into_iter().map(Lid::On));
        order.push(Lid::None);
        let at = order.iter().position(|l| *l == b.lid).unwrap_or(0);
        b.lid = order[(at + 1) % order.len()];
    }

    /// a click: a face of a block, or a button of the panel. true: used
    pub(crate) fn box_press(&mut self, sx: f64, sy: f64) -> bool {
        if self.boxing.is_none() {
            return false;
        }
        if let Some(what) = self.box_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3).map(|b| b.4) {
            match what {
                "ok" => self.box_ok(),
                "lid" => self.box_next_lid(),
                "help" => self.help_toggle(),
                _ => {
                    self.boxing = None;
                    self.note = String::from("from block: cancelled");
                }
            }
            return true;
        }
        if self.box_in_panel(sx, sy) {
            return true;
        }
        if sy < self.bar_h() || sx < self.tree_w() {
            return false;
        }
        let Some((node, face)) = self.box_face_at(sx, sy) else { return false };
        let block = boxwrap::block_of(&self.project, node);
        let Some(b) = &mut self.boxing else { return false };
        if b.node != Some(node) {
            // a new block: this face is its base
            if let Err(e) = block {
                self.note = format!("! {e}");
                return true;
            }
            *b = Boxing { node: Some(node), base: Some(face), open: vec![], lid: Lid::Auto, scroll: 0 };
        } else if b.base == Some(face) {
            self.note = String::from("that is the base; click the faces that stay open, Enter makes the box");
            return true;
        } else {
            match b.open.iter().position(|f| *f == face) {
                Some(i) => {
                    b.open.remove(i);
                }
                None => b.open.push(face),
            }
            if b.lid == Lid::On(face) {
                b.lid = Lid::Auto;
            }
        }
        self.note = match self.box_proposal() {
            Some(Ok(_)) => String::from("from block: click faces to open or close them; Enter (OK) makes the box, Esc cancels"),
            Some(Err(e)) => format!("! {e}"),
            None => String::new(),
        };
        true
    }

    /// a key while the flow is on. true: used
    pub(crate) fn box_key(&mut self, c: char) -> bool {
        if c == '\u{e011}' {
            if self.boxing.is_some() {
                self.boxing = None;
                self.note = String::from("from block: ended");
            } else {
                self.box_start();
            }
            return true;
        }
        if self.boxing.is_none() {
            return false;
        }
        match c {
            '\n' => {
                self.box_ok();
                true
            }
            '\x1b' => {
                self.boxing = None;
                self.note = String::from("from block: cancelled");
                true
            }
            'l' => {
                self.box_next_lid();
                true
            }
            // keys that only change the view leave the flow alone
            'x' | 'h' | 'f' | '!' | 'g' | '~' => false,
            _ => {
                self.boxing = None;
                false
            }
        }
    }

    /// the text of the proposal as lines that fit the panel (the same for the size and the paint)
    fn box_tail(&self) -> Vec<String> {
        let mut tail = vec![];
        match self.box_proposal() {
            Some(Ok((inp, p))) => {
                let text = p.words(&inp);
                for l in text.lines().skip(2) {
                    // long lines are cut into pieces that fit the panel
                    let mut rest = l.to_string();
                    while rest.len() > 29 {
                        let cut = rest[..29].rfind(' ').unwrap_or(29).max(1);
                        tail.push(rest[..cut].to_string());
                        rest = rest[cut..].trim_start().to_string();
                    }
                    tail.push(rest);
                }
            }
            Some(Err(e)) => {
                let mut rest: String = e.trim_start_matches("box: ").to_string();
                while rest.len() > 29 {
                    let cut = rest[..29].rfind(' ').unwrap_or(29).max(1);
                    tail.push(rest[..cut].to_string());
                    rest = rest[cut..].trim_start().to_string();
                }
                tail.push(rest);
            }
            None => {}
        }
        tail
    }

    /// the size of the panel: as tall as its text needs, up to the height of the window
    /// (then the text scrolls). Returns the height, the number of text lines that are shown
    /// and the top of the legend (the buttons stand 24 pixels under the legend).
    fn box_geom(&self) -> (f64, usize, f64) {
        let n = self.box_tail().len();
        // 114: the head and the Lid button; 62: the legend; 10: a margin (OK, Cancel and Help
        // are in the header)
        let most = (self.size.1 as f64 - self.bar_h() - 10.0 - 50.0).max(260.0);
        let want = 114.0 + 20.0 * n as f64 + 8.0 + 62.0 + 10.0;
        let h = want.min(most);
        let vis = (((h - 114.0 - 8.0 - 62.0 - 10.0) / 20.0).floor().max(1.0) as usize).min(n.max(1));
        (h, vis, 114.0 + 20.0 * vis as f64 + 8.0)
    }

    /// the wheel over the panel scrolls the text of the proposal. true: used
    pub(crate) fn box_wheel(&mut self, notches: f64) -> bool {
        if !self.box_in_panel(self.mouse.0, self.mouse.1) {
            return false;
        }
        let (_, vis, _) = self.box_geom();
        let most = self.box_tail().len().saturating_sub(vis);
        if let Some(b) = &mut self.boxing {
            b.scroll = (b.scroll as f64 - notches * 2.0).clamp(0.0, most as f64) as usize;
        }
        true
    }

    fn box_in_panel(&self, sx: f64, sy: f64) -> bool {
        if self.boxing.as_ref().is_none_or(|b| b.base.is_none()) {
            return false;
        }
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        sx >= x && sx < x + 252.0 && sy >= y && sy < y + self.box_geom().0
    }

    /// the buttons of the panel: x, y, width, height, what
    pub(crate) fn box_boxes(&self) -> Vec<(f64, f64, f64, f64, &'static str)> {
        if self.boxing.as_ref().is_none_or(|b| b.base.is_none()) {
            return vec![];
        }
        let (x, y) = (self.size.0 as f64 - 262.0, self.bar_h() + 10.0);
        let mut v = vec![(x + 10.0, y + 86.0, 230.0, 22.0, "lid")];
        v.extend(Self::head_boxes(x, y, 250.0));
        v
    }

    /// the edges of the block in the colour of what they become, and the panel
    pub(crate) fn box_paint(&self, c: &mut crate::view::Canvas) {
        let Some(b) = &self.boxing else { return };
        let (w, h) = self.size;
        let col = |name: &str| self.set.color(&format!("colors.{name}"));
        let prop = self.box_proposal();
        if let (Some(Ok((inp, p))), true) = (&prop, b.node.is_some()) {
            // the edges in the world, wherever the block stands
            for e in &p.edges {
                let color = match e.what {
                    "bend" => col("measure"),
                    "seam" => col("hover_edge"),
                    _ => col("text_hidden"),
                };
                let (a, z) = (self.view.at(&inp.block.world(e.ends[0]), w, h), self.view.at(&inp.block.world(e.ends[1]), w, h));
                c.line(a, z, color, None, true);
                c.line([a[0] + 1.0, a[1] + 1.0, a[2]], [z[0] + 1.0, z[1] + 1.0, z[2]], color, None, true);
            }
        }
        if b.base.is_none() {
            return;
        }
        let (words, dim, hil) = (col("text"), col("text_dim"), col("highlight"));
        let (x, y) = (w as f64 - 262.0, self.bar_h() + 10.0);
        let (ph, vis, legend_y) = self.box_geom();
        let pw = 252.0;
        c.rect(x - 1.0, y - 1.0, pw, ph, hil);
        c.rect(x, y, pw - 2.0, ph - 2.0, col("panel"));
        let name = b.node.and_then(|n| self.project.nodes.get(n)).map_or(String::new(), |n| n.name.clone());
        let mut lines = vec![(format!("From block: {name}"), words), (format!("base {}", b.base.map_or(String::from("?"), |f| f.word())), words)];
        let open: Vec<String> = b.open.iter().map(|f| f.word()).collect();
        lines.push((format!("open: {}", if open.is_empty() { String::from("none") } else { open.join(", ") }), words));
        let tail = self.box_tail();
        // the first line is the header (with OK, Cancel, Help)
        self.head_paint(c, x, y, pw - 2.0, &lines[0].0);
        for (i, (l, color)) in lines.iter().enumerate().skip(1) {
            c.letters(x as isize + 10, y as isize + 6 + 20 * i as isize, l, *color);
        }
        let from = b.scroll.min(tail.len().saturating_sub(vis));
        for (i, l) in tail.iter().skip(from).take(vis).enumerate() {
            c.letters(x as isize + 10, y as isize + 114 + 20 * i as isize, l, dim);
        }
        if tail.len() > vis {
            // the position of the shown part among all the lines
            let (top, len) = (y + 114.0, 20.0 * vis as f64);
            c.rect(x + pw - 10.0, top, 5.0, len, col("tab_strip"));
            c.rect(x + pw - 10.0, top + len * from as f64 / tail.len() as f64, 5.0, (len * vis as f64 / tail.len() as f64).max(8.0), hil);
        }
        // the legend of the colours of the edges
        for (i, (what, color)) in [("bend", col("measure")), ("seam", col("hover_edge")), ("free edge", col("text_hidden"))].into_iter().enumerate() {
            let ly = y + legend_y + 18.0 * i as f64;
            c.rect(x + 10.0, ly + 7.0, 28.0, 3.0, color);
            c.letters(x as isize + 46, ly as isize, what, dim);
        }
        for (bx, by, bw, bh, what) in self.box_boxes() {
            let label = match what {
                "lid" => match b.lid {
                    Lid::Auto => String::from("Lid: program (L)"),
                    Lid::On(f) => format!("Lid: on {} (L)", f.word()),
                    Lid::Split => String::from("Lid: split (L)"),
                    Lid::None => String::from("Lid: none (L)"),
                },
                _ => continue,
            };
            c.rect(bx, by, bw, bh, col("button"));
            c.letters((bx + bw / 2.0) as isize - (label.len() * CHAR_W / 2) as isize, (by + bh / 2.0) as isize - 8, &label, words);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::addons::sheet::boxwrap::Face;
    use crate::app::App;
    use crate::settings::Settings;

    #[test]
    fn boxwrap_window_flow_gives_one_command() {
        let mut a = App::new(Settings::defaults());
        // a block turned in space: the faces are found by how it was made
        a.script("size 1000 700; rect from 0 0 to 2000 400; extrude height 250; turn row Part.1 axis x angle 30; turn row Part.1 axis z angle 20").unwrap();
        // seen from slantwise above, so that three faces show
        a.view.turn = crate::project::mul(&crate::project::around(0, -60.0), &crate::project::around(2, -30.0));
        a.key('x');
        let rows = a.project.recipe().len();
        // the button of the ribbon starts the flow; a click on the block takes its base face
        a.key('\u{e011}');
        assert!(a.boxing.is_some());
        let (w, h) = a.size;
        let mut hits = vec![];
        for i in 1..40 {
            for j in 1..40 {
                let (sx, sy) = (w as f64 * i as f64 / 40.0, h as f64 * j as f64 / 40.0);
                if let Some(f) = a.box_face_at(sx, sy) {
                    if !hits.iter().any(|x: &(f64, f64, (usize, Face))| x.2 == f) {
                        hits.push((sx, sy, f));
                    }
                }
            }
        }
        // three faces of a turned block are in sight
        assert!(hits.len() >= 3, "{hits:?}");
        let (sx, sy, (node, face)) = hits[0];
        assert!(a.box_press(sx, sy));
        assert_eq!(a.boxing.as_ref().map(|b| (b.node, b.base)), Some((Some(node), Some(face))));
        // another face toggles open and closed again
        let (tx, ty, (_, other)) = hits[1];
        assert!(a.box_press(tx, ty));
        assert_eq!(a.boxing.as_ref().unwrap().open, vec![other]);
        assert!(a.box_press(tx, ty));
        assert!(a.boxing.as_ref().unwrap().open.is_empty());
        let _ = a.frame();
        if let Some(b) = &mut a.boxing {
            (b.node, b.base, b.open) = (Some(1), Some(Face::Bottom), vec![Face::Top]);
        }
        let _ = a.frame();
        assert_eq!(a.box_command().unwrap(), "sheet.box part \"Part.1\" base bottom open top");
        // (a middle click is Enter)
        a.press(sx, sy, "middle");
        a.release("middle");
        assert!(a.boxing.is_none(), "{}", a.note);
        assert_eq!(a.project.recipe().len(), rows + 1);
        assert!(a.project.recipe().last().unwrap().starts_with("sheet.box part \"Part.1\" base bottom open top thickness "));
        // Esc leaves the log alone
        a.box_start();
        a.key('\x1b');
        assert!(a.boxing.is_none());
        assert_eq!(a.project.recipe().len(), rows + 1);
    }
}
