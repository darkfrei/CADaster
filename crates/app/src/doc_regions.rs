// regions of a sketch as the commands use them: `extrude ... regions 1,3`, `regions` (the
// list), the choice in the window. The mathematics is in regions.rs; this is a child module
// of doc.rs so that it can read the sketch of a step.
use super::*;
use crate::regions::{self, Ids, Src};

#[derive(Clone, Default, Debug)]
pub(crate) struct SketchRegions {
    pub ids: Ids,
    /// the regions the sketch is made of, each by a point inside it (the reference the log
    /// keeps); None: every closed outline, as before regions
    pub take: Option<Vec<[f64; 2]>>,
    /// what `take` was before a preview changed it
    saved: Option<Option<Vec<[f64; 2]>>>,
    /// the region under the mouse (only the window sets it)
    pub hover: Option<String>,
    /// the choice made with the mouse while a tool is open (ids); every preview takes it
    chosen: Option<Vec<String>>,
}

impl SketchRegions {
    /// an empty sketch, but the counters of the ids go on
    pub fn cleared(&self) -> SketchRegions {
        let mut ids = self.ids.clone();
        ids.update(regions::Arrangement::default());
        SketchRegions { ids, ..Default::default() }
    }
}

/// how a command names regions: by ids as the listing shows them (typed input), or by a
/// point inside each (what the log keeps)
#[derive(Clone, Debug)]
pub(crate) enum TakeIn {
    Ids(Vec<String>),
    At(Vec<[f64; 2]>),
}

/// "1,3" or "1.2,4" as a list of ids
pub(crate) fn read_ids(s: &str) -> Result<Vec<String>, String> {
    let v: Vec<String> = s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let good = |x: &String| x.split('.').all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    if v.is_empty() || !v.iter().all(good) {
        return Err(format!("regions needs ids joined by commas (regions 1,3) or a point in each region (regions at 12.5 30 at 60 30), not {s:?}; `regions` alone lists them"));
    }
    Ok(v)
}

/// the words after `regions`: `1,3` or `at x y [at x y ...]`; and how many words it took
pub(crate) fn read_take(w: &[&str]) -> Result<(TakeIn, usize), String> {
    if w.first() != Some(&"at") {
        return Ok((TakeIn::Ids(read_ids(w.first().copied().unwrap_or(""))?), 1));
    }
    let mut pts = vec![];
    let mut i = 0;
    while w.get(i) == Some(&"at") {
        let n = |k: usize| w.get(i + k).and_then(|s| s.replace(',', ".").parse::<f64>().ok()).filter(|v| v.is_finite());
        match (n(1), n(2)) {
            (Some(x), Some(y)) => pts.push([x, y]),
            _ => return Err(String::from("regions at needs two numbers after every at: regions at 12.5 30 at 60 30")),
        }
        i += 3;
    }
    Ok((TakeIn::At(pts), i))
}

/// a coordinate as the log writes it
fn num(v: f64) -> String {
    let s = format!("{:.4}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
    if s == "-0" { String::from("0") } else { s }
}

/// `at x y at x y`
fn at_words(pts: &[[f64; 2]]) -> String {
    pts.iter().map(|p| format!("at {} {}", num(p[0]), num(p[1]))).collect::<Vec<_>>().join(" ")
}

/// a closed walk as an outline: a whole circle, a polygon, or lines and arcs
pub(crate) fn outline_of(w: &[Piece]) -> Outline {
    if let [Piece::Arc { c, r, sweep, .. }] = w {
        if *sweep >= std::f64::consts::TAU - 1e-9 {
            return Outline::Circle(*c, *r);
        }
    }
    if w.iter().all(|p| matches!(p, Piece::Seg(..))) {
        return Outline::Path(w.iter().map(|p| p.start()).collect());
    }
    Outline::Bent(w.to_vec())
}

/// ids in their natural order: 1, 1.1, 1.2, 2, 10
fn sorted_ids(ids: &[String]) -> Vec<String> {
    let mut v = ids.to_vec();
    let p = |s: &String| s.split('.').map(|n| n.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
    v.sort_by_key(p);
    v
}

fn names(srcs: &[Src]) -> String {
    let lines: Vec<String> = srcs.iter().filter_map(|s| if let Src::Line(i) = s { Some(i.to_string()) } else { None }).collect();
    let circles: Vec<String> = srcs.iter().filter_map(|s| if let Src::Circle(i) = s { Some(i.to_string()) } else { None }).collect();
    let mut out = vec![];
    if !lines.is_empty() {
        out.push(format!("line{} {}", if lines.len() == 1 { "" } else { "s" }, lines.join(", ")));
    }
    if !circles.is_empty() {
        out.push(format!("circle{} {}", if circles.len() == 1 { "" } else { "s" }, circles.join(", ")));
    }
    out.join(" and ")
}

impl Step {
    /// the lines and circles that can bound regions (helper lines `aux` never do)
    #[allow(clippy::type_complexity)]
    fn region_input(&self) -> (Vec<(usize, [f64; 2], [f64; 2])>, Vec<(usize, [f64; 2], f64)>, Vec<(usize, Piece)>) {
        // auxiliary and centre things bound no region (doc.rs: aux_lines, aux_circles)
        let real = || (0..self.lines.len()).filter(|&i| self.aux_lines.get(i).is_none_or(|s| *s == 0));
        let lines = real().filter(|&i| self.bulge[i] == 0.0).map(|i| {
            let (a, b) = self.line(i);
            (i, a, b)
        });
        let arcs = real().filter(|&i| self.bulge[i] != 0.0).map(|i| (i, self.side(i)));
        let circles = (0..self.circles.len()).filter(|&i| self.aux_circles.get(i).is_none_or(|s| *s == 0)).map(|i| {
            let (c, r) = self.circle(i);
            (i, c, r)
        });
        (lines.collect(), circles.collect(), arcs.collect())
    }

    /// the regions anew after a change of the sketch; the ids follow the rule of regions.rs.
    /// The regions the body is made of follow their ids: a point that lay in region 3 moves
    /// to the inner point of region 3 (or of its pieces 3.1, 3.2 when it was cut). A change
    /// that takes such a region away is refused.
    pub(super) fn refresh_regions(&mut self) -> Result<(), String> {
        let (l, c, a) = self.region_input();
        let before: Option<Vec<([f64; 2], Option<String>)>> = self.regions.take.as_ref().map(|pts| {
            let ids = &self.regions.ids;
            pts.iter().map(|p| (*p, ids.arr.region_at(*p).map(|i| ids.ids[i].clone()))).collect()
        });
        self.regions.ids.update(regions::arrange_arcs(&l, &c, &a));
        let Some(before) = before else { return Ok(()) };
        let ids = &self.regions.ids;
        let mut now: Vec<usize> = vec![];
        for (p, id) in before {
            let found = id.map(|id| ids.find(&id)).unwrap_or_default();
            match found.is_empty() {
                false => now.extend(found),
                // never another region in its place, even one that lies under the point now
                true => return Err(format!("refused: this change takes away the region at {} {} that the body is made of (choose the regions anew: regions, then extrude ... regions ...)", num(p[0]), num(p[1]))),
            }
        }
        now.sort();
        now.dedup();
        self.regions.take = Some(now.iter().map(|&i| ids.arr.regions[i].inside).collect());
        Ok(())
    }

    /// the regions (numbers in the arrangement) these ids name; unknown ids are refused
    fn region_indices(&self, take: &[String]) -> Result<Vec<usize>, String> {
        let mut out = vec![];
        for t in take {
            let found = self.regions.ids.find(t);
            if found.is_empty() {
                let known = sorted_ids(&self.regions.ids.ids);
                return Err(match known.is_empty() {
                    true => format!("there is no region {t}: the sketch has no closed region"),
                    false => format!("there is no region {t}; the regions of this sketch are {} (`regions` lists them)", known.join(", ")),
                });
            }
            out.extend(found);
        }
        out.sort();
        out.dedup();
        Ok(out)
    }

    /// the regions that hold these points; a point in no region is refused
    fn indices_at(&self, pts: &[[f64; 2]]) -> Result<Vec<usize>, String> {
        let mut out = vec![];
        for p in pts {
            out.push(self.regions.ids.arr.region_at(*p).ok_or(format!("no closed region at {} {} (any more); `regions` lists them with a point inside each", num(p[0]), num(p[1])))?);
        }
        out.sort();
        out.dedup();
        Ok(out)
    }

    /// the points of the regions a command names
    fn points_of(&self, t: &TakeIn) -> Result<Vec<[f64; 2]>, String> {
        let idx = match t {
            TakeIn::Ids(v) => self.region_indices(v)?,
            TakeIn::At(p) => self.indices_at(p)?,
        };
        Ok(idx.iter().map(|&i| self.regions.ids.arr.regions[i].inside).collect())
    }

    /// the regions taken, melted where they share an edge: every separate piece as its outer
    /// outline and its holes
    fn region_islands(&self, pts: &[[f64; 2]]) -> Result<Vec<(Outline, Vec<Outline>)>, String> {
        let idx = self.indices_at(pts)?;
        Ok(self.regions.ids.arr.union(&idx).iter().map(|(o, h)| (outline_of(o), h.iter().map(|x| outline_of(x)).collect())).collect())
    }

    /// the outlines the body is made of: the regions taken, or every closed outline
    pub(super) fn outlines(&self) -> Vec<Outline> {
        match &self.regions.take {
            None => self.plain_outlines(),
            Some(t) => self.region_islands(t).map(|v| v.into_iter().flat_map(|(o, h)| std::iter::once(o).chain(h)).collect()).unwrap_or_default(),
        }
    }

    /// the regions the old rule takes: inside an odd number of closed outlines
    fn default_regions(&self) -> Vec<usize> {
        let all = self.plain_outlines();
        let holds = |o: &Outline, q: [f64; 2]| match o {
            Outline::Circle(c, r) => (q[0] - c[0]).hypot(q[1] - c[1]) < *r,
            Outline::Path(p) => {
                let w: Vec<Piece> = (0..p.len()).map(|i| Piece::Seg(p[i], p[(i + 1) % p.len()])).collect();
                regions::winding(&w, q) != 0
            }
            Outline::Bent(w) => regions::winding(w, q) != 0,
        };
        let arr = &self.regions.ids.arr;
        (0..arr.regions.len()).filter(|&i| all.iter().filter(|o| holds(o, arr.regions[i].inside)).count() % 2 == 1).collect()
    }

    /// the ids of these regions, for words to the person
    fn ids_of(&self, idx: &[usize]) -> String {
        sorted_ids(&idx.iter().map(|&i| self.regions.ids.ids[i].clone()).collect::<Vec<_>>()).join(", ")
    }

    /// refuses a choice the tool cannot make, in plain words
    fn check_take(&self, take: &[[f64; 2]], first: bool, word: &str) -> Result<(), String> {
        let islands = self.region_islands(take)?;
        let ids = self.ids_of(&self.indices_at(take)?);
        if islands.is_empty() {
            return Err(format!("{word}: no region is taken"));
        }
        if first && islands.len() > 1 {
            return Err(format!("{word}: the regions {ids} make {} separate pieces, but a part is one body; take regions that touch along a line, or make a part of each (make regions ...)", islands.len()));
        }
        if !first && islands.iter().any(|i| !i.1.is_empty()) {
            return Err(format!("{word}: on a face a region with a hole cannot be added or cut yet; take the ring around the hole as pieces, or the hole as a region of its own"));
        }
        Ok(())
    }
}

impl Doc {
    /// sets the regions the open sketch is made of (None: as before regions); `word` names
    /// the command in a refusal
    pub(super) fn take_regions(&mut self, take: Option<TakeIn>, word: &str) -> Result<(), String> {
        let pts = match &take {
            None => None,
            Some(t) => {
                let pts = self.step().points_of(t)?;
                let first = self.at == 0 || word == "revolve" || word == "sheet.plate";
                self.step().check_take(&pts, first, word)?;
                Some(pts)
            }
        };
        self.step_mut().regions.take = pts;
        Ok(())
    }

    /// a preview with the regions of these ids (None: the old rule); ended by a command or
    /// cancel_preview. The choice may be one the tool refuses (check_regions says why): the
    /// person may be on the way to a good one
    pub fn preview_regions(&mut self, take: Option<Vec<String>>) -> Result<(), String> {
        self.step_mut().regions.chosen = take;
        self.apply_chosen_regions();
        Ok(())
    }

    /// a preview takes the regions chosen with the mouse (Doc::preview calls it)
    pub(super) fn apply_chosen_regions(&mut self) {
        let s = self.step();
        let Some(c) = s.regions.chosen.clone() else { return };
        let pts = s.points_of(&TakeIn::Ids(c)).unwrap_or_default();
        let r = &mut self.step_mut().regions;
        if r.saved.is_none() {
            r.saved = Some(r.take.clone());
        }
        r.take = Some(pts);
    }

    /// the choice made with the mouse, for the part a preview is shown on (Project::preview)
    pub fn region_choice(&self) -> Option<Vec<String>> {
        self.step().regions.chosen.clone()
    }

    pub fn set_region_choice(&mut self, choice: Option<Vec<String>>) {
        self.step_mut().regions.chosen = choice;
    }

    /// the tool is closed: the choice of the mouse is forgotten
    pub fn end_region_choice(&mut self) {
        let r = &mut self.step_mut().regions;
        r.chosen = None;
        r.hover = None;
    }

    /// would the tool take the regions of these ids (the plain words of the refusal when not)
    pub fn check_regions(&self, take: &[String]) -> Result<(), String> {
        let first = self.face.is_none() && self.at == 0 || self.step().how != How::Pull;
        let pts = self.step().points_of(&TakeIn::Ids(take.to_vec()))?;
        self.step().check_take(&pts, first, "regions")
    }

    pub(super) fn restore_regions(&mut self) {
        let r = &mut self.step_mut().regions;
        r.hover = None;
        if let Some(t) = r.saved.take() {
            r.take = t;
            let _ = self.rebuild();
        }
    }

    /// the ids of the regions of the open sketch
    pub fn region_ids(&self) -> Vec<String> {
        self.step().regions.ids.ids.clone()
    }

    /// the regions the old rule takes
    pub fn default_region_ids(&self) -> Vec<String> {
        let s = self.step();
        s.default_regions().into_iter().map(|i| s.regions.ids.ids[i].clone()).collect()
    }

    // the regions taken now (numbers in the arrangement): the choice of the mouse, the
    // command, or the old rule
    fn taken_now(&self) -> Vec<usize> {
        let s = self.step();
        match (&s.regions.chosen, &s.regions.take) {
            (Some(c), _) => s.region_indices(c).unwrap_or_default(),
            (None, Some(t)) => s.indices_at(t).unwrap_or_default(),
            (None, None) => s.default_regions(),
        }
    }

    pub fn taken_region_ids(&self) -> Vec<String> {
        let s = self.step();
        self.taken_now().into_iter().map(|i| s.regions.ids.ids[i].clone()).collect()
    }

    /// the choice made in the window, as words for the command: "" when there is none or it
    /// is the same as the old rule; else `regions at x y ...`
    pub fn region_words(&self) -> String {
        let s = self.step();
        if s.regions.chosen.is_none() && s.regions.take.is_none() {
            return String::new();
        }
        let (mut a, mut b) = (self.taken_now(), s.default_regions());
        a.sort();
        b.sort();
        if a == b {
            return String::new();
        }
        format!(" regions {}", at_words(&a.iter().map(|&i| s.regions.ids.arr.regions[i].inside).collect::<Vec<_>>()))
    }

    /// a command with `regions <ids>` as the log keeps it: `regions at x y ...` (a point in
    /// each region; ids are only what the person reads)
    pub fn regions_at_form(&self, cmd: &str) -> Result<String, String> {
        let t: Vec<&str> = cmd.split(' ').collect();
        if !matches!(t.first().copied(), Some("extrude" | "make" | "revolve" | "sheet.plate")) {
            return Ok(cmd.to_string());
        }
        let Some(k) = t.iter().position(|w| *w == "regions") else { return Ok(cmd.to_string()) };
        match t.get(k + 1) {
            Some(&"at") | None => Ok(cmd.to_string()),
            Some(ids) => {
                let pts = self.step().points_of(&TakeIn::Ids(read_ids(ids)?))?;
                let mut out: Vec<String> = t[..=k].iter().map(|x| x.to_string()).collect();
                out.push(at_words(&pts));
                out.extend(t[k + 2..].iter().map(|x| x.to_string()));
                Ok(out.join(" "))
            }
        }
    }

    /// the region of the open sketch under a point of it
    pub fn region_at(&self, q: [f64; 2]) -> Option<String> {
        let s = self.step();
        s.regions.ids.arr.region_at(q).map(|i| s.regions.ids.ids[i].clone())
    }

    pub fn set_region_hover(&mut self, id: Option<String>) -> bool {
        let r = &mut self.step_mut().regions;
        let changed = r.hover != id;
        r.hover = id;
        changed
    }

    pub fn region_hover(&self) -> Option<String> {
        self.step().regions.hover.clone()
    }

    /// the walks of a region (outer first), for drawing
    pub fn region_walks(&self, id: &str) -> Vec<Vec<Piece>> {
        let s = self.step();
        let Some(i) = s.regions.ids.ids.iter().position(|x| x == id) else { return vec![] };
        let (o, h) = s.regions.ids.arr.region_walks(i);
        std::iter::once(o).chain(h).collect()
    }

    /// the inner point of a region
    pub fn region_inside(&self, id: &str) -> [f64; 2] {
        let s = self.step();
        s.regions.ids.ids.iter().position(|x| x == id).map_or([0.0; 2], |i| s.regions.ids.arr.regions[i].inside)
    }

    /// the regions a command names, as separate pieces with their holes (for make)
    pub(crate) fn region_pieces(&self, take: &TakeIn) -> Result<Vec<(Outline, Vec<Outline>)>, String> {
        let s = self.step();
        s.region_islands(&s.points_of(take)?)
    }

    /// `at x y ...` of the regions of the open sketch whose inner point lies in the piece
    pub fn regions_at_inside(&self, outer: &Outline, holes: &[Outline]) -> String {
        let s = self.step();
        let a = &s.regions.ids.arr;
        let h: Vec<Vec<Piece>> = holes.iter().map(walk_of).collect();
        let w = walk_of(outer);
        at_words(&a.regions.iter().map(|r| r.inside).filter(|q| regions::inside(&w, &h, *q)).collect::<Vec<_>>())
    }

    /// `regions`: the list of the regions of the open sketch
    pub fn regions_list(&self) -> String {
        let s = self.step();
        let (a, ids) = (&s.regions.ids.arr, &s.regions.ids.ids);
        let dflt = s.default_regions();
        let taken: Option<Vec<usize>> = s.regions.take.as_ref().map(|t| s.indices_at(t).unwrap_or_default());
        let mut out = vec![];
        let sketch = self.at + 1;
        if a.regions.is_empty() {
            out.push(format!("sketch {sketch} has no closed region"));
        } else {
            out.push(format!("{} region{} in sketch {sketch} (taken by default: {}){}:", a.regions.len(), if a.regions.len() == 1 { "" } else { "s" }, if dflt.is_empty() { String::from("none") } else { s.ids_of(&dflt) }, match &taken {
                Some(t) => format!("; the body takes {}", s.ids_of(t)),
                None => String::new(),
            }));
            let mut order: Vec<usize> = (0..a.regions.len()).collect();
            order.sort_by(|&x, &y| {
                let p = |s: &str| s.split('.').map(|n| n.parse::<u64>().unwrap_or(0)).collect::<Vec<_>>();
                p(&ids[x]).cmp(&p(&ids[y]))
            });
            for i in order {
                let r = &a.regions[i];
                let (o, h) = a.region_walks(i);
                let arcs = o.iter().chain(h.iter().flatten()).any(|p| matches!(p, Piece::Arc { sweep, .. } if *sweep < std::f64::consts::TAU - 1e-9));
                out.push(format!("  {}: at {} {}, area {} mm2, bounded by {}{}{}{}", ids[i], num(r.inside[0]), num(r.inside[1]), short(r.area), names(&r.key), match h.len() {
                    0 => String::new(),
                    1 => String::from(", 1 hole"),
                    n => format!(", {n} holes"),
                }, if arcs { ", with arcs" } else { "" }, if dflt.contains(&i) { ", taken by default" } else { "" }));
            }
        }
        if !a.unused.is_empty() {
            out.push(format!("bound nothing: {}", names(&a.unused)));
        }
        if !a.zero.is_empty() {
            out.push(format!("of no length: {}", names(&a.zero)));
        }
        out.join("\n")
    }
}

/// the sketch commands that draw a piece of regions in a new sketch (for make), and whether
/// they need a choice of regions afterwards (arcs: the whole circles are drawn)
pub(crate) fn sketch_commands(outer: &Outline, holes: &[Outline]) -> (Vec<String>, bool) {
    let mut cmds = vec![];
    let mut choose = false;
    for o in std::iter::once(outer).chain(holes.iter()) {
        match o {
            Outline::Circle(c, r) => cmds.push(format!("circle at {} {} radius {}", c[0], c[1], r)),
            Outline::Path(p) => cmds.push(format!("poly points {}", p.iter().map(|q| format!("{} {}", q[0], q[1])).collect::<Vec<_>>().join(" "))),
            Outline::Bent(w) => {
                choose = true;
                for p in w {
                    match *p {
                        Piece::Seg(a, b) => cmds.push(format!("chain points {} {} {} {}", a[0], a[1], b[0], b[1])),
                        Piece::Arc { c, r, .. } => cmds.push(format!("circle at {} {} radius {}", c[0], c[1], r)),
                    }
                }
            }
        }
    }
    (cmds, choose)
}

/// a closed outline as a walk
fn walk_of(o: &Outline) -> Vec<Piece> {
    match o {
        Outline::Circle(c, r) => {
            let p = [c[0] + r, c[1]];
            vec![Piece::Arc { from: p, to: p, c: *c, r: *r, ccw: true, sweep: std::f64::consts::TAU }]
        }
        Outline::Path(p) => (0..p.len()).map(|i| Piece::Seg(p[i], p[(i + 1) % p.len()])).collect(),
        Outline::Bent(w) => w.clone(),
    }
}

