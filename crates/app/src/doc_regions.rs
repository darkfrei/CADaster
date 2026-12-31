// regions of a sketch as the commands use them: `extrude ... regions 1,3`, `regions` (the
// list), the choice in the window. The mathematics is in regions.rs; this is a child module
// of doc.rs so that it can read the sketch of a step.
use super::*;
use crate::regions::{self, Ids, Src};
#[path = "doc_wall.rs"]
mod wall;
pub(crate) use wall::WallPiece;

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
    /// outlines and runs chosen with the mouse, beside the cells of `chosen`
    whole: Vec<Pick>,
    /// outlines taken away from them
    out: Vec<Name>,
    /// for these: outlines inside are no holes (the setting sketch.inner_outlines = ignore)
    flat: bool,
    /// what `take` was named by, when outlines or runs are in it: `take` is found anew from it after a change
    made_of: Option<Wish>,
    /// the sketch lies on a face: its border, in the coordinates of the sketch
    pub border: Option<Border>,
}

/// the border of the flat faces of a body that lie in the plane of a sketch
#[derive(Clone, Default, Debug)]
pub(crate) struct Border {
    /// closed walks: the outside and the holes of every such face
    pub walks: Vec<Vec<Piece>>,
    /// why it bounds nothing, when it cannot
    pub why: Option<String>,
    /// the body it was read from: volume, faces, steps of the part
    pub of: (u64, usize, usize),
}

/// one thing a pull takes
#[derive(Clone, Debug, PartialEq)]
pub enum Pick {
    /// the cell with this id, or the one that holds this point
    Id(String),
    At([f64; 2]),
    /// an outline as it was drawn, whole
    Outline(Name),
    /// a closed way through lines that share end points
    Run(Vec<usize>),
}

/// an outline: by its number in the list (from 1), or by a line or circle it is made of (what the log keeps)
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Name {
    Number(usize),
    Line(usize),
    Circle(usize),
}

/// what a pull takes when outlines or runs are named
#[derive(Clone, Default, Debug, PartialEq)]
pub struct Wish {
    pub picks: Vec<Pick>,
    /// outlines taken away from them
    pub holes: Vec<Name>,
    /// outlines that lie inside a picked one are holes in it (true when not said)
    pub inner: Option<bool>,
}

/// the choice of the mouse as it goes from the sketch to the part a preview is shown on
#[derive(Clone, Default, Debug)]
pub struct Choice(Option<Vec<String>>, Vec<Pick>, bool, Vec<Name>);

impl SketchRegions {
    /// an empty sketch, but the counters of the ids go on
    pub fn cleared(&self) -> SketchRegions {
        let mut ids = self.ids.clone();
        ids.update(regions::Arrangement::default());
        SketchRegions { ids, border: self.border.clone(), ..Default::default() }
    }
}

/// how a command names regions: by ids as the listing shows them (typed input), or by a
/// point inside each (what the log keeps)
#[derive(Clone, Debug)]
pub(crate) enum TakeIn {
    Ids(Vec<String>),
    At(Vec<[f64; 2]>),
    /// outlines and runs, maybe cells beside them
    Whole(Wish),
}

/// "1,3" or "1.2,4" as a list of ids
pub(crate) fn read_ids(s: &str) -> Result<Vec<String>, String> {
    let v: Vec<String> = s.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
    let good = |x: &String| x.strip_prefix(regions::REST).map_or(x.as_str(), |n| if n.is_empty() { "1" } else { n.trim_start_matches('.') }).split('.').all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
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

/// the words that say what a pull takes from the sketch
pub(crate) const TAKES: [&str; 5] = ["regions", "outline", "hole", "run", "inner"];

/// all of these words as they stand in a line, `regions 1,3 outline 2 hole 3 run 0 5 inner holes`: what they name
/// and how many words that took. Cells alone read as `read_take` reads them
pub(crate) fn read_takes(w: &[&str]) -> Result<(TakeIn, usize), String> {
    if w.first() == Some(&"regions") {
        let (t, n) = read_take(&w[1..])?;
        if w.get(n + 1).is_none_or(|x| !TAKES.contains(x)) {
            return Ok((t, n + 1));
        }
    }
    let mut wish = Wish::default();
    let mut i = 0;
    while let Some(word) = w.get(i).filter(|x| TAKES.contains(x)) {
        i += 1;
        // the numbers after the word: 3 or 3,4 or 3 4
        let numbers = |from: usize| {
            let mut v = vec![];
            let mut k = from;
            while let Some(n) = w.get(k).and_then(|x| x.split(',').filter(|p| !p.is_empty()).map(|p| p.parse::<usize>().ok()).collect::<Option<Vec<_>>>()).filter(|n| !n.is_empty()) {
                v.extend(n);
                k += 1;
            }
            (v, k)
        };
        match *word {
            "regions" => {
                let (t, n) = read_take(&w[i..])?;
                match t {
                    TakeIn::Ids(v) => wish.picks.extend(v.into_iter().map(Pick::Id)),
                    TakeIn::At(v) => wish.picks.extend(v.into_iter().map(Pick::At)),
                    TakeIn::Whole(_) => {}
                }
                i += n;
            }
            "inner" => {
                wish.inner = Some(match w.get(i) {
                    Some(&"holes") => true,
                    Some(&"ignore") => false,
                    _ => return Err(String::from("inner is holes (an outline inside a picked one is a hole in it) or ignore (only the outlines named after hole are)")),
                });
                i += 1;
            }
            "run" => {
                let (v, k) = numbers(i);
                if v.is_empty() {
                    return Err(String::from("run needs the numbers of lines in their order (run 0 5 6); where there is only one way the lines between may be left out"));
                }
                wish.picks.push(Pick::Run(v));
                i = k;
            }
            word => {
                let kind = w.get(i).copied().filter(|x| ["line", "circle"].contains(x));
                let (v, k) = numbers(i + kind.is_some() as usize);
                if v.is_empty() {
                    return Err(format!("{word} needs the number of an outline as `regions` lists it ({word} 1), or a line or circle of it ({word} line 4, {word} circle 0)"));
                }
                for n in v {
                    let name = match kind {
                        Some("line") => Name::Line(n),
                        Some(_) => Name::Circle(n),
                        None => Name::Number(n),
                    };
                    if word == "hole" { wish.holes.push(name) } else { wish.picks.push(Pick::Outline(name)) }
                }
                i = k;
            }
        }
    }
    if wish.picks.is_empty() {
        return Err(String::from("hole and inner say what is taken away from an outline or a run: name one (outline 1 hole 2)"));
    }
    Ok((TakeIn::Whole(wish), i))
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
        if *sweep >= std::f64::consts::TAU - num!(angle.full_turn.solids) {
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
    if srcs.iter().any(|s| matches!(s, Src::Face(_))) {
        out.push(String::from("the border of the face"));
    }
    out.join(" and ")
}

impl Step {
    /// the lines and circles that can bound regions (helper lines `aux` never do)
    #[allow(clippy::type_complexity)]
    fn region_input(&self) -> (Vec<(usize, [f64; 2], [f64; 2])>, Vec<(usize, [f64; 2], f64)>, Vec<(usize, Piece)>) {
        // auxiliary and centre things bound no region (doc.rs: aux_lines, aux_circles)
        let real = || (0..self.lines.len()).filter(|&i| self.aux_lines.get(i).is_none_or(|s| *s == 0));
        let lines = real().filter(|&i| self.straight(i)).map(|i| {
            let (a, b) = self.line(i);
            (i, a, b)
        });
        let arcs = real().filter(|&i| !self.straight(i)).map(|i| (i, self.side(i)));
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
        let border = self.regions.border.as_ref().map_or(&[][..], |b| &b.walks[..]);
        let (arr, rest) = regions::arrange_on_face(&l, &c, &a, border);
        self.regions.ids.update_on_face(arr, &rest);
        if self.regions.made_of.is_some() {
            return self.follow_wish(before.unwrap_or_default());
        }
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
            TakeIn::Whole(w) => self.wish_cells(w)?,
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
        let arr = &self.regions.ids.arr;
        (0..arr.regions.len()).filter(|&i| all.iter().filter(|o| holds(o, arr.regions[i].inside)).count() % 2 == 1).collect()
    }

    /// for every region: does it lie in each of the closed outlines
    pub(super) fn held_regions(&self) -> Vec<Vec<bool>> {
        let all = self.plain_outlines();
        self.regions.ids.arr.regions.iter().map(|r| all.iter().map(|o| holds(o, r.inside)).collect()).collect()
    }

    /// the ids of these regions, for words to the person
    fn ids_of(&self, idx: &[usize]) -> String {
        sorted_ids(&idx.iter().map(|&i| self.regions.ids.ids[i].clone()).collect::<Vec<_>>()).join(", ")
    }

    /// are these regions together just the drawn outlines? Not so when an outline inside another one shares a
    /// side with it (the two make ONE notched outline, the lines alone are two): a command has to name them then
    fn lines_give(&self, idx: &[usize]) -> bool {
        let areas = |v: Vec<Outline>| {
            let mut a: Vec<String> = v.iter().map(|o| short(crate::model::area(o))).collect();
            a.sort();
            a
        };
        let of = self.regions.ids.arr.union(idx).iter().flat_map(|(o, h)| std::iter::once(o).chain(h).map(|w| outline_of(w)).collect::<Vec<_>>()).collect();
        areas(of) == areas(self.plain_outlines())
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
        let r = &mut self.step_mut().regions;
        r.take = pts;
        r.made_of = match take {
            Some(TakeIn::Whole(w)) => Some(w),
            _ => None,
        };
        Ok(())
    }

    /// a preview takes the regions chosen with the mouse (Doc::preview calls it)
    pub(super) fn apply_chosen_regions(&mut self) {
        let s = self.step();
        let Some(c) = s.regions.chosen.clone() else { return };
        let mut pts = s.points_of(&TakeIn::Ids(c)).unwrap_or_default();
        pts.extend(s.points_of(&TakeIn::Whole(s.chosen_wish(s.regions.whole.clone()))).unwrap_or_default());
        let r = &mut self.step_mut().regions;
        // (what names the regions of the step stays: a preview changes no line of the sketch)
        if r.saved.is_none() {
            r.saved = Some(r.take.clone());
        }
        r.take = Some(pts);
    }

    /// the outlines a pull takes, with what the mouse has chosen (of a copy: the choice is taken over)
    pub(super) fn taken(&mut self) -> Vec<Outline> {
        self.apply_chosen_regions();
        self.step().outlines()
    }

    /// the choice made with the mouse, for the part a preview is shown on (Project::preview)
    pub fn region_choice(&self) -> Choice {
        let r = &self.step().regions;
        Choice(r.chosen.clone(), r.whole.clone(), r.flat, r.out.clone())
    }

    pub fn set_region_choice(&mut self, choice: Choice) {
        let r = &mut self.step_mut().regions;
        (r.chosen, r.whole, r.flat, r.out) = (choice.0, choice.1, choice.2, choice.3);
    }

    /// the tool is closed: the choice of the mouse is forgotten
    pub fn end_region_choice(&mut self) {
        let r = &mut self.step_mut().regions;
        r.chosen = None;
        r.whole.clear();
        r.out.clear();
        r.hover = None;
        self.choose_leans(None);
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
            (Some(c), _) => {
                let mut v = s.region_indices(c).unwrap_or_default();
                v.extend(s.wish_cells(&s.chosen_wish(s.regions.whole.clone())).unwrap_or_default());
                v.sort();
                v.dedup();
                v
            }
            (None, Some(t)) => s.indices_at(t).unwrap_or_default(),
            (None, None) => s.default_regions(),
        }
    }

    pub fn taken_region_ids(&self) -> Vec<String> {
        let s = self.step();
        self.taken_now().into_iter().map(|i| s.regions.ids.ids[i].clone()).collect()
    }

    /// the choice made in the window, as words for the command: "" when there is none or it
    /// is what a command without the word takes (the old rule, and the drawn lines give the same outlines);
    /// else `regions at x y ...`
    pub fn region_words(&self) -> String {
        let s = self.step();
        if s.regions.chosen.is_none() && s.regions.take.is_none() {
            return String::new();
        }
        if !s.regions.whole.is_empty() {
            return self.whole_words();
        }
        let (mut a, mut b) = (self.taken_now(), s.default_regions());
        a.sort();
        b.sort();
        if a == b && s.lines_give(&b) {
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

    /// the regions of the smallest closed outline that holds this point of the sketch (no outline does: the region alone)
    pub(crate) fn outline_region_ids(&self, q: [f64; 2]) -> Vec<String> {
        let s = self.step();
        let (arr, ids) = (&s.regions.ids.arr, &s.regions.ids.ids);
        let Some(at) = arr.region_at(q) else { return vec![] };
        let inside = arr.regions[at].inside;
        let best = s.plain_outlines().into_iter().filter(|o| holds(o, inside)).min_by(|a, b| crate::model::area(a).abs().total_cmp(&crate::model::area(b).abs()));
        match best {
            None => vec![ids[at].clone()],
            Some(o) => (0..arr.regions.len()).filter(|&i| holds(&o, arr.regions[i].inside)).map(|i| ids[i].clone()).collect(),
        }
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
                let arcs = o.iter().chain(h.iter().flatten()).any(|p| matches!(p, Piece::Arc { sweep, .. } if *sweep < std::f64::consts::TAU - num!(angle.full_turn.solids)));
                out.push(format!("  {}: at {} {}, area {} mm2, bounded by {}{}{}{}", ids[i], num(r.inside[0]), num(r.inside[1]), short(r.area), names(&r.key), match h.len() {
                    0 => String::new(),
                    1 => String::from(", 1 hole"),
                    n => format!(", {n} holes"),
                }, match (arcs, o.iter().chain(h.iter().flatten()).any(|p| matches!(p, Piece::Curve(_)))) {
                    (true, true) => ", with arcs and curves",
                    (true, false) => ", with arcs",
                    (false, true) => ", with curves",
                    _ => "",
                }, if dflt.contains(&i) { ", taken by default" } else { "" }));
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
                        Piece::Curve(s) => cmds.push(crate::curve_words::span_command(&s)),
                    }
                }
            }
        }
    }
    (cmds, choose)
}

/// does this point lie inside the outline
fn holds(o: &Outline, q: [f64; 2]) -> bool {
    match o {
        Outline::Circle(c, r) => (q[0] - c[0]).hypot(q[1] - c[1]) < *r,
        Outline::Path(p) => {
            let w: Vec<Piece> = (0..p.len()).map(|i| Piece::Seg(p[i], p[(i + 1) % p.len()])).collect();
            regions::winding(&w, q) != 0
        }
        Outline::Bent(w) => regions::winding(w, q) != 0,
    }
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

// ------------------------------------------------------------------------ outlines and runs, whole

impl Step {
    /// what an outline is made of, by its place in the drawing: its lines, or its circle
    fn outline_named(&self, k: usize) -> Option<Name> {
        match self.closed.get(k)? {
            Closed::Path(p) | Closed::Open(p) => self.lines_of(p).first().map(|l| Name::Line(*l)),
            Closed::Circle(i) => Some(Name::Circle(*i)),
        }
    }

    /// the place in the drawing of the outline a name means; it must be closed and real
    fn outline_place(&self, n: &Name) -> Result<usize, String> {
        let k = match *n {
            Name::Number(n) => n.checked_sub(1).filter(|k| *k < self.closed.len()).ok_or(match self.closed.len() {
                0 => format!("there is no outline {n}: the sketch is empty"),
                m => format!("there is no outline {n}: they are 1 to {m} (`regions` lists them)"),
            })?,
            Name::Line(l) => self.closed.iter().position(|c| matches!(c, Closed::Path(p) | Closed::Open(p) if self.lines_of(p).contains(&l))).ok_or(format!("there is no line {l} in this sketch"))?,
            Name::Circle(c) => self.closed.iter().position(|x| matches!(x, Closed::Circle(i) if *i == c)).ok_or(format!("there is no circle {c} in this sketch"))?,
        };
        if matches!(self.closed[k], Closed::Open(_)) {
            return Err(format!("outline {} is an open chain of lines: it bounds nothing by itself (run takes a closed way through lines of several outlines)", k + 1));
        }
        match self.outline_walk(k) {
            Some(_) => Ok(k),
            None => Err(format!("outline {} has an auxiliary or center line: it is no outline (aux line N off makes it real again)", k + 1)),
        }
    }

    /// the outline drawn at this place as a closed walk; None: open or auxiliary
    fn outline_walk(&self, k: usize) -> Option<Vec<Piece>> {
        match self.closed.get(k)? {
            Closed::Path(p) => {
                let l = self.lines_of(p);
                (!l.iter().any(|&l| self.aux_lines[l] != 0)).then(|| l.iter().map(|&l| self.side(l)).collect())
            }
            Closed::Circle(i) => (self.aux_circles[*i] == 0).then(|| {
                let (c, r) = self.circle(*i);
                walk_of(&Outline::Circle(c, r))
            }),
            Closed::Open(_) => None,
        }
    }

    fn net(&self) -> regions::Net {
        let (l, _, a) = self.region_input();
        regions::Net::new(&l, &a)
    }

    /// does the outline at place k lie wholly inside this walk, touching it nowhere
    fn lies_inside(&self, k: usize, walk: &[Piece]) -> bool {
        let Some(own) = self.outline_walk(k) else { return false };
        let arr = &self.regions.ids.arr;
        let mut on = arr.pts.iter().filter(|p| own.iter().any(|w| w.dist(**p) <= arr.eps)).peekable();
        on.peek().is_some() && on.all(|p| regions::winding(walk, *p) != 0 && walk.iter().all(|w| w.dist(*p) > arr.eps))
    }

    /// the cells a closed walk encloses, less the holes; `own`: the outline it is (never its own hole)
    fn walk_cells(&self, walk: &[Piece], own: Option<usize>, w: &Wish) -> Result<Vec<usize>, String> {
        let mut holes = vec![];
        for h in &w.holes {
            let k = self.outline_place(h)?;
            if own == Some(k) {
                return Err(format!("outline {} cannot be a hole in itself", k + 1));
            }
            holes.push(k);
        }
        if w.inner != Some(false) {
            holes.extend((0..self.closed.len()).filter(|&k| own != Some(k) && self.lies_inside(k, walk)));
        }
        let holes: Vec<Vec<Piece>> = holes.into_iter().filter_map(|k| self.outline_walk(k)).collect();
        let arr = &self.regions.ids.arr;
        let v: Vec<usize> = (0..arr.regions.len()).filter(|&i| regions::winding(walk, arr.regions[i].inside) != 0 && holes.iter().all(|h| regions::winding(h, arr.regions[i].inside) == 0)).collect();
        match v.is_empty() {
            true => Err(String::from("nothing is left of it: its holes take all")),
            false => Ok(v),
        }
    }

    /// the cells one pick stands for
    fn pick_cells(&self, p: &Pick, w: &Wish) -> Result<Vec<usize>, String> {
        match p {
            Pick::Id(id) => self.region_indices(std::slice::from_ref(id)),
            Pick::At(q) => self.indices_at(std::slice::from_ref(q)),
            Pick::Outline(n) => {
                let k = self.outline_place(n)?;
                self.walk_cells(&self.outline_walk(k).unwrap_or_default(), Some(k), w).map_err(|e| format!("outline {}: {e}", k + 1))
            }
            Pick::Run(names) => {
                let net = self.net();
                let run = net.read(names)?;
                net.simple(&run)?;
                self.walk_cells(&net.walk(&run), None, w).map_err(|e| format!("run {names:?}: {e}"))
            }
        }
    }

    /// things chosen with the mouse as a wish
    fn chosen_wish(&self, picks: Vec<Pick>) -> Wish {
        Wish { picks, holes: self.regions.out.clone(), inner: Some(!self.regions.flat) }
    }

    /// the cells of everything a wish names
    fn wish_cells(&self, w: &Wish) -> Result<Vec<usize>, String> {
        let mut out = vec![];
        for p in &w.picks {
            out.extend(self.pick_cells(p, w)?);
        }
        out.sort();
        out.dedup();
        Ok(out)
    }

    /// after a change of the sketch: outlines and runs are what their lines enclose now, cells follow
    /// their ids (`before`: the points taken, and the id each had)
    fn follow_wish(&mut self, before: Vec<([f64; 2], Option<String>)>) -> Result<(), String> {
        let Some(mut w) = self.regions.made_of.take() else { return Ok(()) };
        for p in &mut w.picks {
            if let Pick::At(q) = p {
                // the point the wish names is the inner point of a cell taken
                let id = before.iter().min_by(|a, b| (a.0[0] - q[0]).hypot(a.0[1] - q[1]).total_cmp(&(b.0[0] - q[0]).hypot(b.0[1] - q[1]))).and_then(|b| b.1.clone());
                if let Some(&i) = id.map(|id| self.regions.ids.find(&id)).unwrap_or_default().first() {
                    *q = self.regions.ids.arr.regions[i].inside;
                }
            }
        }
        let idx = self.wish_cells(&w).map_err(|e| format!("refused: this change takes away what the body is made of ({e})"))?;
        self.regions.take = Some(idx.iter().map(|&i| self.regions.ids.arr.regions[i].inside).collect());
        self.regions.made_of = Some(w);
        Ok(())
    }

    /// the words the log keeps: cells by a point inside, outlines by their first line or their circle, runs by all
    /// their lines, and what happens to outlines inside
    fn wish_words(&self, w: &Wish) -> Result<String, String> {
        self.wish_cells(w)?;
        let named = |n: &Name| -> Result<String, String> {
            Ok(match self.outline_named(self.outline_place(n)?) {
                Some(Name::Circle(i)) => format!("circle {i}"),
                Some(Name::Line(i)) => format!("line {i}"),
                _ => String::new(),
            })
        };
        let cells: Vec<Pick> = w.picks.iter().filter(|p| matches!(p, Pick::Id(_) | Pick::At(_))).cloned().collect();
        let mut out = vec![];
        if !cells.is_empty() {
            let idx = self.wish_cells(&Wish { picks: cells, ..Default::default() })?;
            out.push(format!("regions {}", at_words(&idx.iter().map(|&i| self.regions.ids.arr.regions[i].inside).collect::<Vec<_>>())));
        }
        for p in &w.picks {
            match p {
                Pick::Outline(n) => out.push(format!("outline {}", named(n)?)),
                Pick::Run(l) => out.push(format!("run {}", self.net().read(l)?.lines.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(" "))),
                _ => {}
            }
        }
        for h in &w.holes {
            out.push(format!("hole {}", named(h)?));
        }
        out.push(String::from(if w.inner == Some(false) { "inner ignore" } else { "inner holes" }));
        Ok(out.join(" "))
    }

    /// nothing was chosen, and an outline lies whole inside another one (the bowl of a letter): the inside of it is a hole, as in a new body.
    /// (Up to 0.0.98 such a pull was refused: the inner outline added or took away nothing.) Outlines that cross: None, each is pulled
    fn nested(&self) -> Option<Vec<usize>> {
        let (arr, all) = (&self.regions.ids.arr, self.plain_outlines());
        // (with a border of the face the rest of the face is a region too)
        let inside: Vec<usize> = arr.regions.iter().map(|r| all.iter().filter(|o| holds(o, r.inside)).count()).collect();
        if all.len() < 2 || inside.iter().filter(|n| **n > 0).count() != all.len() {
            return None;
        }
        let idx: Vec<usize> = (0..inside.len()).filter(|&i| inside[i] % 2 == 1).collect();
        arr.union(&idx).iter().any(|i| !i.1.is_empty()).then_some(idx)
    }

    /// the regions taken as pieces of a pull on a face, with which of their walls lie on its border. Empty: only
    /// cells without holes that keep clear of the border (every one is a boss or a pocket of its own)
    pub(super) fn face_pieces(&self) -> Vec<model::FacePiece> {
        if self.op == Op::New || self.how != How::Pull {
            return vec![];
        }
        let arr = &self.regions.ids.arr;
        let idx = match &self.regions.take {
            Some(take) => self.indices_at(take).unwrap_or_default(),
            None => match self.nested() {
                Some(idx) => idx,
                None => return vec![],
            },
        };
        let border = self.regions.border.as_ref().map_or(&[][..], |b| &b.walks[..]);
        let islands = arr.union(&idx);
        if islands.iter().all(|i| i.1.is_empty()) && !idx.iter().any(|&i| arr.meets(i, border)) {
            return vec![];
        }
        let on = |p: &Piece| [p.start(), p.middle(), p.end()].iter().all(|q| border.iter().flatten().any(|b| b.dist(*q) <= num!(relative.factor_on_tolerance.drawing_face_pieces) * arr.eps));
        let wall = |w: &Vec<Piece>| {
            let n = w.iter().filter(|p| on(p)).count();
            (outline_of(w), if n == 0 { model::Wall::Drawn } else if n == w.len() { model::Wall::Border } else { model::Wall::Both })
        };
        islands.iter().map(|(o, h)| model::FacePiece { outer: wall(o), holes: h.iter().map(wall).collect() }).collect()
    }

    /// a pull on a face that takes every outline: where the wall over each of them stands (as face_pieces says it)
    pub(super) fn outline_walls(&self) -> Vec<model::Wall> {
        let (None, Some(b), true) = (&self.regions.take, &self.regions.border, self.op != Op::New && self.how == How::Pull) else { return vec![] };
        let eps = 10.0 * self.regions.ids.arr.eps;
        let on = |p: &Piece| [p.start(), p.middle(), p.end()].iter().all(|q| b.walks.iter().flatten().any(|w| w.dist(*q) <= eps));
        self.plain_outlines().iter().map(|o| {
            let w = walk_of(o);
            match w.iter().filter(|p| on(p)).count() {
                0 => model::Wall::Drawn,
                n if n == w.len() => model::Wall::Border,
                _ => model::Wall::Both,
            }
        }).collect()
    }

    /// an outline or a run is taken whole, and a cell of it reaches the border of the face
    pub(super) fn over_edge(&self) -> bool {
        let (Some(w), Some(take), Some(b), true) = (&self.regions.made_of, &self.regions.take, &self.regions.border, self.op != Op::New) else { return false };
        w.picks.iter().any(|p| matches!(p, Pick::Outline(_) | Pick::Run(_))) && self.indices_at(take).is_ok_and(|v| v.iter().any(|&i| self.regions.ids.arr.meets(i, &b.walks)))
    }

    /// is this circle the inside of what is taken: Some(false) when the taken region lies around it
    pub(super) fn circle_taken(&self, circle: usize) -> Option<bool> {
        let take = self.regions.take.as_ref()?;
        let (c, r) = self.circle(circle);
        let round = |o: &Outline| matches!(o, Outline::Circle(d, q) if (d[0] - c[0]).hypot(d[1] - c[1]) <= num!(length.same_geometry.model) && (q - r).abs() <= num!(length.same_geometry.model));
        let islands = self.region_islands(take).ok()?;
        islands.iter().find_map(|(o, h)| if round(o) { Some(true) } else { h.iter().any(round).then_some(false) })
    }
}

/// the border of the flat faces of `body` that lie in the plane `f` and look the way its normal does, as closed walks
/// in the x y of `f`; `base`: the plane the body is built on
pub(crate) fn face_border(body: &cadaster_kernel::Body, base: &Frame, f: &Frame) -> Result<Vec<Vec<Piece>>, String> {
    use cadaster_kernel::{Edge, Surface};
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let turned = |v: [f64; 3]| [0, 1, 2].map(|i| base.u[i] * v[0] + base.v[i] * v[1] + base.n[i] * v[2]);
    let flat = |p: [f64; 3]| {
        let q = base.at(p[0], p[1], p[2]);
        let d = [0, 1, 2].map(|i| q[i] - f.o[i]);
        [dot(d, f.u), dot(d, f.v)]
    };
    let mut out = vec![];
    for face in &body.faces {
        let Surface::Plane { origin, normal } = &face.surface else { continue };
        let at = base.at(origin[0], origin[1], origin[2]);
        if dot(turned(*normal), f.n) < 1.0 - num!(angle.parallel.model) || dot([0, 1, 2].map(|i| at[i] - f.o[i]), f.n).abs() > num!(length.lies_on.model_side_along) {
            continue;
        }
        for l in std::iter::once(&face.outer).chain(&face.inner) {
            let mut walk = vec![];
            for &(e, back) in l {
                if !matches!(body.edges[e.0 as usize], Edge::Line { .. } | Edge::Circle { .. } | Edge::Arc { .. }) {
                    let v = body.edge_spans(e, back, &flat).ok_or("an edge of it is a curve that is no row of spans (a thread, or a spline of a high degree)")?;
                    walk.extend(v.into_iter().map(Piece::Curve));
                    continue;
                }
                let (a, b) = body.edge_ends(e, back);
                let (a, b) = (flat(body.vertices[a.0 as usize]), flat(body.vertices[b.0 as usize]));
                walk.push(match &body.edges[e.0 as usize] {
                    Edge::Line { .. } => Piece::Seg(a, b),
                    Edge::Circle { center, radius, .. } => Piece::Arc { from: a, to: a, c: flat(*center), r: *radius, ccw: true, sweep: std::f64::consts::TAU },
                    Edge::Arc { center, axis, radius, .. } => {
                        let (c, ccw) = (flat(*center), (dot(turned(*axis), f.n) > 0.0) != back);
                        let ang = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
                        let sweep = if ccw { ang(b) - ang(a) } else { ang(a) - ang(b) }.rem_euclid(std::f64::consts::TAU);
                        Piece::Arc { from: a, to: b, c, r: *radius, ccw, sweep }
                    }
                    _ => return Err(String::from("an edge of it is a curve of an unknown kind")),
                });
            }
            if !walk.is_empty() {
                out.push(walk);
            }
        }
    }
    match out.iter().map(|w| w.len()).sum::<usize>() {
        n if n > BORDER_MOST => Err(format!("it has {n} edges, more than {BORDER_MOST}")),
        _ => Ok(out),
    }
}

/// a border with more edges is not cut with the drawing (every line drawn would take seconds)
const BORDER_MOST: usize = 400;

impl Doc {
    /// the border of the faces of this part in a plane (in the coordinates of the part), and the body it was read from
    pub(crate) fn border_in(&self, f: &Frame) -> Border {
        let of = self.body_mark();
        match self.bare_body().and_then(|(b, base)| face_border(&b, &base, f)) {
            Ok(walks) => Border { walks, why: None, of },
            Err(e) => Border { walks: vec![], why: Some(e), of },
        }
    }

    /// an earlier step was changed: the steps after it that are made of regions of a face get the border that face has now
    /// (their cells follow their ids: `rest` is the rest of the new face)
    pub(super) fn borders_after(&mut self) -> Result<(), String> {
        for k in self.at + 1..self.steps.len() {
            let r = &self.steps[k].regions;
            if r.take.is_none() || r.border.is_none() || self.steps[k].height.is_none() {
                continue;
            }
            let frame = self.frame_of(k);
            let (body, base, _) = self.own_body(k)?;
            let walks = face_border(&body, &base, &frame).map_err(|e| format!("step {}: the face under it: {e}", k + 1))?;
            let s = &mut self.steps[k];
            if let Some(b) = &mut s.regions.border {
                b.walks = walks;
            }
            s.refresh_regions()?;
        }
        Ok(())
    }

    /// what tells the body of now from the one before a change
    pub(crate) fn body_mark(&self) -> (u64, usize, usize) {
        self.part.as_ref().map_or((0, 0, 0), |p| (p.volume.to_bits(), p.faces, self.steps.len()))
    }

    pub(crate) fn border(&self) -> Option<&Border> {
        self.step().regions.border.as_ref()
    }

    /// the face under the open sketch has this border now
    pub(crate) fn set_border(&mut self, b: Option<Border>) -> Result<(), String> {
        let s = self.step_mut();
        s.regions.border = b;
        s.refresh_regions()
    }

    /// a command that names cells, outlines or runs as the log keeps it, and what was filled in. `inner`: what outlines
    /// inside a picked one are when the line does not say (the setting sketch.inner_outlines)
    pub fn takes_form(&self, cmd: &str, inner: bool) -> Result<(String, Option<String>), String> {
        let t: Vec<&str> = cmd.split(' ').collect();
        let Some((from, to)) = takes_in(&t) else { return Ok((cmd.to_string(), None)) };
        if !t[from..to].iter().any(|w| TAKES[1..].contains(w)) {
            return self.regions_at_form(cmd).map(|c| (c, None));
        }
        let (TakeIn::Whole(mut wish), n) = read_takes(&t[from..to])? else { return Ok((cmd.to_string(), None)) };
        let said = wish.inner.is_none().then(|| format!("inner {}", if inner { "holes" } else { "ignore" }));
        wish.inner.get_or_insert(inner);
        let mut out: Vec<String> = t[..from].iter().map(|x| x.to_string()).collect();
        out.push(self.step().wish_words(&wish)?);
        out.extend(t[from + n..].iter().map(|x| x.to_string()));
        Ok((out.join(" "), said))
    }

    /// what a command names, each thing by itself: every outline and every run, and the cells as far as they touch
    /// (for make: a part of each)
    pub(crate) fn take_pieces(&self, take: &TakeIn) -> Result<Vec<(Outline, Vec<Outline>)>, String> {
        let TakeIn::Whole(w) = take else { return self.region_pieces(take) };
        let (s, mut out) = (self.step(), vec![]);
        let cells: Vec<Pick> = w.picks.iter().filter(|p| matches!(p, Pick::Id(_) | Pick::At(_))).cloned().collect();
        let mut sets = vec![];
        if !cells.is_empty() {
            sets.push(s.wish_cells(&Wish { picks: cells, ..Default::default() })?);
        }
        for p in w.picks.iter().filter(|p| matches!(p, Pick::Outline(_) | Pick::Run(_))) {
            sets.push(s.pick_cells(p, w)?);
        }
        for v in sets {
            out.extend(s.regions.ids.arr.union(&v).iter().map(|(o, h)| (outline_of(o), h.iter().map(|x| outline_of(x)).collect())));
        }
        Ok(out)
    }

    // ---- the choice of the window

    pub(crate) fn net(&self) -> regions::Net {
        self.step().net()
    }

    /// a closed run as a pick: the outline that was drawn with just these lines, else the run
    pub(crate) fn pick_of(&self, lines: &[usize]) -> Pick {
        let s = self.step();
        let net = s.net();
        let mut own: Vec<usize> = lines.to_vec();
        own.sort();
        let same = |c: &Closed| matches!(c, Closed::Path(p) if {
            let mut l: Vec<usize> = s.lines_of(p).iter().filter_map(|&l| net.known(l)).collect();
            l.sort();
            l == own
        });
        match s.closed.iter().position(same).and_then(|k| s.outline_named(k)) {
            Some(n) => Pick::Outline(n),
            None => Pick::Run(lines.to_vec()),
        }
    }

    /// may this be picked (the plain words when not)
    pub(crate) fn check_pick(&self, p: &Pick) -> Result<(), String> {
        self.step().pick_cells(p, &self.step().chosen_wish(vec![])).map(|_| ())
    }

    /// the outlines and runs chosen
    pub(crate) fn whole_picks(&self) -> Vec<Pick> {
        self.step().regions.whole.clone()
    }

    /// chosen from now on: these outlines and runs, and these cells beside them; `inner`: outlines inside are holes
    pub(crate) fn choose(&mut self, whole: Vec<Pick>, cells: Vec<String>, inner: bool) {
        let r = &mut self.step_mut().regions;
        (r.whole, r.chosen, r.flat) = (whole, Some(cells), !inner);
        self.apply_chosen_regions();
    }

    /// the outlines that are holes in what is taken, chosen in the panel
    pub(crate) fn out_picks(&self) -> Vec<Name> {
        self.step().regions.out.clone()
    }

    pub(crate) fn choose_out(&mut self, out: Vec<Name>) {
        self.step_mut().regions.out = out;
    }

    /// the cells chosen by themselves (not those only an outline or a run covers); None: nothing was chosen yet
    pub(crate) fn chosen_cells(&self) -> Option<Vec<String>> {
        self.step().regions.chosen.clone()
    }

    /// the words of a choice with outlines or runs in it
    fn whole_words(&self) -> String {
        let s = self.step();
        let mut picks: Vec<Pick> = s.regions.chosen.iter().flatten().cloned().map(Pick::Id).collect();
        picks.extend(s.regions.whole.iter().cloned());
        s.wish_words(&s.chosen_wish(picks)).map_or(String::new(), |w| format!(" {w}"))
    }

    /// how many parts `make` makes of the choice
    pub(crate) fn choice_count(&self) -> Option<usize> {
        let s = self.step();
        let cells = s.regions.chosen.as_ref()?;
        let picks: Vec<Pick> = cells.iter().cloned().map(Pick::Id).chain(s.regions.whole.iter().cloned()).collect();
        if picks.is_empty() {
            return Some(0);
        }
        Some(self.take_pieces(&TakeIn::Whole(s.chosen_wish(picks))).map_or(0, |v| v.len()))
    }

    /// the walk of a pick, for drawing (None: cells)
    pub(crate) fn pick_walk(&self, p: &Pick) -> Option<Vec<Piece>> {
        let s = self.step();
        match p {
            Pick::Outline(n) => s.outline_walk(s.outline_place(n).ok()?),
            Pick::Run(l) => {
                let net = s.net();
                net.read(l).ok().map(|r| net.walk(&r))
            }
            _ => None,
        }
    }

    /// the closed real outlines as they were drawn: number in the list, name, area
    pub(crate) fn drawn_outlines(&self) -> Vec<(usize, Name, f64)> {
        let s = self.step();
        (0..s.closed.len()).filter_map(|k| Some((k + 1, s.outline_named(k)?, regions::walk_area(&s.outline_walk(k)?).abs()))).collect()
    }

    /// the area of a cell
    pub(crate) fn cell_area(&self, id: &str) -> f64 {
        let r = &self.step().regions.ids;
        r.ids.iter().position(|x| x == id).map_or(0.0, |i| r.arr.regions[i].area)
    }

    /// `regions`: first the outlines as they were drawn, then the cells
    pub fn takes_list(&self) -> String {
        let s = self.step();
        let mut out = vec![];
        if !s.closed.is_empty() {
            out.push(format!("{} outline{} as drawn (whole: outline 1):", s.closed.len(), if s.closed.len() == 1 { "" } else { "s" }));
        }
        for (k, c) in s.closed.iter().enumerate() {
            let what = match c {
                Closed::Path(p) | Closed::Open(p) => names(&s.lines_of(p).into_iter().map(Src::Line).collect::<Vec<_>>()),
                Closed::Circle(i) => format!("circle {i}"),
            };
            out.push(format!("  outline {}: {what}, {}", k + 1, match (c, s.outline_walk(k)) {
                (Closed::Open(_), _) => String::from("not closed"),
                (_, None) => String::from("auxiliary: no outline"),
                (_, Some(w)) => format!("closed, area {} mm2", short(regions::walk_area(&w).abs())),
            }));
        }
        out.push(format!("cells, as all lines cut the plane: {}", self.regions_list()));
        if let Some(why) = self.border().and_then(|b| b.why.as_ref()) {
            out.push(format!("the border of the face bounds no cell: {why}"));
        }
        out.join("\n")
    }
}

/// from where to where the words about what is taken stand in a line that has them (extrude, make, revolve,
/// sheet.plate); a name of a sketch after `sketches` is no such word
pub(crate) fn takes_in(t: &[&str]) -> Option<(usize, usize)> {
    if !matches!(t.first().copied(), Some("extrude" | "make" | "revolve" | "sheet.plate")) {
        return None;
    }
    let end = t.iter().position(|w| *w == "sketches").unwrap_or(t.len());
    let from = t[..end].iter().position(|w| TAKES.contains(w))?;
    Some((from, end))
}

// the inner form (inner.rs): what the mouse has chosen or points at is not kept
inner_fields!(Border { walks, why, of });
inner_enum!(Pick { 0 Id(s), 1 At(p), 2 Outline(n), 3 Run(l) });
inner_enum!(Name { 0 Number(n), 1 Line(n), 2 Circle(n) });
inner_fields!(Wish { picks, holes, inner });
inner_fields!(SketchRegions { ids, take, made_of, border ; saved, hover, chosen, whole, out, flat });
