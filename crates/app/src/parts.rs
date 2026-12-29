// BODY, PART, INSTANCE: three levels, kept apart (docs/spec-standard-parts-executions.md, DECISIONS.md "Three levels").
//
//   body      the geometry: a Doc. It lies in ONE row (Kind::Part), its number is `Doc::body`
//   part      what is bought or made: a body and the words that do not change it (material, density, strength, coating,
//             article number, colour). A line of the parts list: `Item`, in `Project::items`
//   instance  a row of the tree: a part in one place. Three kinds of rows are instances:
//               Kind::Part(doc)     it carries the body itself
//               Kind::Sharer(row)   a part of its own, or the same bought part once more; its body lies in that row
//               Kind::Instance(row) made with `instance`: it has no part of its own, it IS the part of that row
//
// So a row names its part (`Node::item`, of an Instance: that of its row, `leader`), a part names its body (`Item::body`),
// and `owner` leads from any of them to the row with the Doc. What lives with the body and what with the part:
// everything that changes the shape is in the Doc, everything else is in `Words`.
//
// Who keeps the lists right: `sync_items`, after every line. A row without a part gets one, two parts with the same body
// and the same words are one, a part without a row is gone, the smallest free number is given next. So a file from before
// 0.0.75 needs nothing special: its lines make rows, and equal bolts fall together.
//
// Two rows share a body when they are the same model of a library (`Doc::model`), or when a part was split off
// (`part set` on some of its instances). When the row that carries the body goes, the body is handed to the next
// (`hand_over`).
//
// Commands:
//   part set row <rows> [all] | part set part <n>   material|density|strength|coating|article|color <v or off>
//   replace row <rows> [all] [except <rows>] with part <n> | row <name> | <library command>
//   replace part <n> [except <rows>] with ...
//   parts                                     (the parts list: a question, App asks it)
// In the log a part is never called by its number but by a row that has it: numbers are given anew.
use super::*;
use crate::pairs::{self, Ctx, Form, Norm, Out, REST};
use std::collections::{BTreeMap, BTreeSet};

/// what a part is beside its shape. An empty article number means: not entered yet
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Words {
    pub material: Option<String>,
    /// g/cm3; None: that of the material in the library
    pub density: Option<f64>,
    pub strength: Option<String>,
    pub coating: Option<String>,
    pub article: Option<String>,
    pub color: Option<u32>,
}

/// a PART: one line of the parts list
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Item {
    /// from 1; a freed number is used again
    pub number: usize,
    /// the number of its body (`Doc::body`)
    pub body: usize,
    pub words: Words,
}

inner_fields!(Words { material, density, strength, coating, article, color });
inner_fields!(Item { number, body, words });

/// the words a line can give to a part, in the order of the log
pub(crate) const WORDS: [&str; 6] = ["material", "density", "strength", "coating", "article", "color"];

/// a word and its new text (None: taken away)
type Change = Vec<(&'static str, Option<String>)>;

impl Words {
    fn put(&mut self, name: &str, value: Option<String>) -> Result<(), String> {
        match name {
            "material" => {
                // (a density belongs to the material it was given with)
                if self.material != value {
                    self.density = None;
                }
                self.material = value;
            }
            "density" => {
                self.density = value.map(|v| v.replace(',', ".").parse::<f64>().ok().filter(|d| d.is_finite() && *d > 0.0).ok_or(format!("density is a number above 0 in g/cm3, not {v}"))).transpose()?;
            }
            "strength" => self.strength = value,
            "coating" => self.coating = value,
            "article" => self.article = value,
            _ => {
                let read = |c: &str| u32::from_str_radix(c.trim_start_matches('#'), 16).ok().filter(|_| c.trim_start_matches('#').len() == 6);
                self.color = value.map(|c| read(&c).ok_or("color needs #rrggbb (for example color #c04020) or off")).transpose()?;
            }
        }
        Ok(())
    }

    fn change(&mut self, change: &Change) -> Result<(), String> {
        change.iter().try_for_each(|(n, v)| self.put(n, v.clone()))
    }

    /// the words of a line that makes a part (a command of a library)
    fn of_line(canon: &str) -> Result<Words, String> {
        let mut w = Words::default();
        for n in &WORDS[..5] {
            if let Some(v) = pairs::word_value(canon, n) {
                w.put(n, Some(v.trim_matches('"').to_string()))?;
            }
        }
        Ok(w)
    }

    /// "8.8, steel, zinc plated"; empty: nothing is said
    pub(crate) fn text(&self) -> String {
        [&self.strength, &self.material, &self.coating].into_iter().flatten().cloned().collect::<Vec<_>>().join(", ")
    }

    /// the lines that give a part these words again (a part saved by itself)
    pub(crate) fn lines(&self) -> Vec<String> {
        let mut v: Vec<String> = vec![];
        v.extend(self.material.as_ref().map(|m| format!("material name {}", nice(m))));
        v.extend(self.density.map(|d| format!("density {d}")));
        v.extend(self.strength.as_ref().map(|s| format!("strength {}", nice(s))));
        v.extend(self.coating.as_ref().map(|s| format!("coating {}", nice(s))));
        v.extend(self.article.as_ref().map(|s| format!("article {}", nice(s))));
        v.extend(self.color.map(|c| format!("color hex #{c:06x}")));
        v
    }
}

fn nice(t: &str) -> String {
    format!("\"{}\"", t.trim_matches('"'))
}

fn quoted(rows: &[String]) -> String {
    rows.iter().map(|r| nice(r)).collect::<Vec<_>>().join(" ")
}

/// the smallest number from 1 that is not used
fn lowest(used: &BTreeSet<usize>) -> usize {
    (1..).find(|n| !used.contains(n)).unwrap_or(1)
}

/// a mass as people write it
pub(crate) fn grams(g: f64) -> String {
    if g >= 1000.0 { format!("{:.3} kg", g / 1000.0) } else { format!("{g:.2} g") }
}

/// FNV-1a, 64 bit: the same on every computer
fn fnv(text: &[u8], from: u64) -> u64 {
    text.iter().fold(from, |h, b| (h ^ *b as u64).wrapping_mul(0x100_0000_01b3))
}
const FNV: u64 = 0xcbf2_9ce4_8422_2325;

/// the shape of a body as a number, in its own coordinates: its corners rounded to 1e-6 mm in a fixed order, how many faces
/// it has, its volume. A copy has the same, a mirror image has not
fn shape_mark(p: &Part) -> u64 {
    let round = |x: f64| (x * num!(output.rounding.model_closed_words)).round() as i64;
    let mut v: Vec<[i64; 3]> = p.solid.vertices.iter().map(|q| q.map(round)).collect();
    v.sort_unstable();
    let mut h = fnv(&(p.faces as u64).to_le_bytes(), FNV);
    if p.volume.is_finite() {
        h = fnv(&round(p.volume / num!(output.rounding.model_edge_line)).to_le_bytes(), h);
    }
    v.iter().flatten().fold(h, |h, x| fnv(&x.to_le_bytes(), h))
}

// ---------------------------------------------------------------- the lines

const FORM_SET: Form = Form {
    cmd: "part set",
    example: "part set row \"Bolt M8x30.2\" material \"Stainless 1.4301 (304)\"   or   part set part 3 article 4711   or   part set row \"Cover.1\" all coating off   (the selected rows when row is left out; all, or part <n>: every instance of that part)",
    names: &[("row", REST), ("all", 0), ("part", 1), ("material", REST), ("density", 1), ("strength", REST), ("coating", REST), ("article", REST), ("color", 1)],
    repeat: &["row"],
    text: &["row", "part", "material", "density", "strength", "coating", "article", "color"],
};
const REPLACE_EXAMPLE: &str = "replace row \"Bolt M8x30.1\" with fasteners.bolt size M10 length 40   or   replace row \"Bolt M8x30.1\" with part 3   or   replace part 1 except \"Bolt M8x30.4\" with part 3   (the selected rows when row is left out)";

/// a line `replace ...`, read
#[derive(Debug, PartialEq)]
struct Replace {
    rows: Vec<String>,
    all: bool,
    part: Option<String>,
    except: Vec<String>,
    /// `row "A"`, `part 3` or the command of a library
    with: String,
}

fn bare(w: &str) -> String {
    w.trim_matches('"').to_string()
}

/// names of rows: each in quotes, or the words of one name
fn row_names(v: &[String]) -> Vec<String> {
    match v.iter().any(|w| w.starts_with('"')) {
        true => v.iter().map(|w| bare(w)).collect(),
        false if v.is_empty() => vec![],
        false => vec![v.join(" ")],
    }
}

impl Replace {
    fn read(t: &[String]) -> Result<Replace, String> {
        let no = |what: &str| format!("replace: {what}. Example: {REPLACE_EXAMPLE}");
        let at = t.iter().position(|w| w == "with").ok_or_else(|| no("with is missing: what comes in their place"))?;
        let (head, mut tail) = (&t[..at], &t[at + 1..]);
        let mut except: Vec<String> = vec![];
        let skip_row = |v: &[String]| v.iter().skip(usize::from(v.first().is_some_and(|w| w == "row"))).cloned().collect::<Vec<_>>();
        if let Some(e) = tail.iter().position(|w| w == "except") {
            except = row_names(&skip_row(&tail[e + 1..]));
            tail = &tail[..e];
            if except.is_empty() {
                return Err(no("except: which rows"));
            }
        }
        let mut r = Replace { rows: vec![], all: false, part: None, except, with: tail.join(" ") };
        if tail.is_empty() {
            return Err(no("with: what comes in their place"));
        }
        let mut k = 0;
        while k < head.len() {
            let end = (k + 1..head.len()).find(|&j| matches!(head[j].as_str(), "row" | "all" | "part" | "except")).unwrap_or(head.len());
            match head[k].as_str() {
                "row" if k == 0 || head[k - 1] != "except" => r.rows.extend(row_names(&head[k + 1..end])),
                "row" => r.except.extend(row_names(&head[k + 1..end])),
                "all" => r.all = true,
                "part" if end == k + 2 => r.part = Some(head[k + 1].clone()),
                "except" => r.except.extend(row_names(&head[k + 1..end])),
                w => return Err(no(&format!("{w} is not understood here"))),
            }
            k = end;
        }
        if r.part.is_some() && !r.rows.is_empty() {
            return Err(no("row and part together: give one of them"));
        }
        Ok(r)
    }

    fn line(&self) -> String {
        let mut s = String::from("replace");
        if let Some(p) = &self.part {
            s += &format!(" part {p}");
        }
        if !self.rows.is_empty() {
            s += &format!(" row {}", quoted(&self.rows));
        }
        if self.all {
            s += " all";
        }
        if !self.except.is_empty() {
            s += &format!(" except {}", quoted(&self.except));
        }
        format!("{s} with {}", self.with)
    }
}

/// `part set ...` and `replace ...` as pairs.rs hands them over (`args`: what stands after these words)
pub(crate) fn line(cmd: &str, args: &[String], c: &Ctx) -> Result<Norm, String> {
    if cmd == "replace" {
        let mut r = Replace::read(args)?;
        let mut defaults = vec![];
        if r.rows.is_empty() && r.part.is_none() {
            if c.selected.is_empty() {
                return Err(format!("replace: nothing is selected: select a row or name one. Example: {REPLACE_EXAMPLE}"));
            }
            r.rows = c.selected.iter().map(|s| bare(s)).collect();
            defaults.push(format!("the selected row{} {}", if r.rows.len() == 1 { "" } else { "s" }, quoted(&r.rows)));
        }
        let canon = r.line();
        return Ok(Norm { pos: canon.clone(), canon, defaults });
    }
    let f = &FORM_SET;
    let p = pairs::parse(f, args)?;
    let mut o = Out::new();
    pairs::only_one(f, &p, "row", "part")?;
    match p.one("part") {
        Some(n) => o.put("part", vec![n.to_string()]),
        None => {
            pairs::rows_sel(f, &p, c, &mut o, false, false)?;
        }
    }
    if p.has("all") {
        o.put("all", vec![]);
    }
    let mut any = false;
    for n in WORDS {
        let Some(v) = p.get(n) else { continue };
        let text = v.iter().map(|w| w.trim_matches('"')).collect::<Vec<_>>().join(" ");
        if text.trim().is_empty() {
            return Err(pairs::refuse(f, &format!("{n} is empty (off takes it away)")));
        }
        Words::default().put(n, (text != "off").then(|| text.clone()))?;
        o.put(n, vec![if text == "off" || (n == "color" || n == "density") { text } else { nice(&text) }]);
        any = true;
    }
    if !any {
        return Err(pairs::refuse(f, "say what changes: material, density, strength, coating, article or color"));
    }
    let n = o.finish(f.cmd, String::new());
    Ok(Norm { pos: n.canon.clone(), ..n })
}

/// the line after `with` of a line `replace`, when it is the command of a library
pub(crate) fn replaced_by(cmd: &str) -> Option<(String, String)> {
    let t = pairs::tokens(cmd);
    if t.first()? != "replace" {
        return None;
    }
    let r = Replace::read(&t[1..]).ok()?;
    r.with.split_whitespace().next()?.contains('.').then(|| {
        let made = r.with.clone();
        // (what stands before `with`, so that the line can be put together again)
        (Replace { with: String::new(), ..r }.line().trim_end().to_string(), made)
    })
}

// ---------------------------------------------------------------- the lists

impl Project {
    /// the document of a row: its own, or the one of the row that carries its body
    pub(crate) fn doc_at(&self, i: usize) -> Option<&Doc> {
        match &self.nodes.get(self.owner(i))?.kind {
            Kind::Part(d) => Some(d),
            _ => None,
        }
    }

    /// the row that says which part this is: of an instance the row it was made from, else the row itself
    pub(crate) fn leader(&self, i: usize) -> usize {
        match self.nodes[i].kind {
            Kind::Instance(s) => s,
            _ => i,
        }
    }

    /// the row that is the ACTIVE part when this one is activated: a bought part itself, else the row with the body
    pub(crate) fn workable(&self, i: usize) -> usize {
        match self.doc_at(i).is_some_and(crate::addons::library::protected) {
            true => self.leader(i),
            false => self.owner(i),
        }
    }

    /// the row stands for a part (its own or that of another row); no sketch, no assembly, no array
    pub(crate) fn is_place(&self, i: usize) -> bool {
        matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Sharer(_) | Kind::Instance(_)) && !self.is_sketch(i)
    }

    /// the part of a row
    pub(crate) fn item_of(&self, i: usize) -> Option<&Item> {
        let n = self.nodes.get(self.leader(i))?.item;
        self.items.iter().find(|x| x.number == n)
    }

    /// its words (of a row without a part: none are said)
    pub(crate) fn words_of(&self, i: usize) -> Words {
        self.item_of(i).map(|x| x.words.clone()).unwrap_or_default()
    }

    /// the rows with this part that say so themselves (without those made with `instance`)
    fn rows_of_item(&self, number: usize) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&i| self.nodes[i].item == number && matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Sharer(_))).collect()
    }

    /// every place a part stands in
    pub(crate) fn places_of_item(&self, number: usize) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&i| self.is_place(i) && self.nodes[self.leader(i)].item == number).collect()
    }

    /// the BODIES of the project: their number and the row that carries them
    pub(crate) fn bodies(&self) -> Vec<(usize, usize)> {
        self.nodes.iter().enumerate().filter_map(|(i, n)| match &n.kind {
            Kind::Part(d) if !d.free => Some((d.body?, i)),
            _ => None,
        }).collect()
    }

    // every body has a number of its own
    fn number_bodies(&mut self) {
        let mut used = BTreeSet::new();
        for n in &mut self.nodes {
            if let Kind::Part(d) = &mut n.kind {
                // (a number that is there twice came with a copy of the document)
                d.body = d.body.filter(|b| !d.free && used.insert(*b));
            }
        }
        for n in &mut self.nodes {
            if let Kind::Part(d) = &mut n.kind {
                if d.body.is_none() && !d.free {
                    let b = lowest(&used);
                    used.insert(b);
                    d.body = Some(b);
                }
            }
        }
    }

    /// after every line: every body has a number, every row a part; equal parts are one, a part nobody uses is gone
    pub(super) fn sync_items(&mut self) {
        self.number_bodies();
        let mut numbers: BTreeSet<usize> = self.items.iter().map(|x| x.number).collect();
        for i in 0..self.nodes.len() {
            if !matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Sharer(_)) || self.is_sketch(i) {
                self.nodes[i].item = 0;
                continue;
            }
            let body = self.doc_at(i).and_then(|d| d.body).unwrap_or(0);
            let now = self.items.iter().find(|x| x.number == self.nodes[i].item);
            if now.is_some_and(|x| x.body == body) {
                continue;
            }
            let words = now.map(|x| x.words.clone()).unwrap_or_default();
            let number = lowest(&numbers);
            numbers.insert(number);
            self.items.push(Item { number, body, words });
            self.nodes[i].item = number;
        }
        self.items.sort_by_key(|x| x.number);
        let mut to: BTreeMap<usize, usize> = BTreeMap::new();
        for (k, x) in self.items.iter().enumerate() {
            if let Some(first) = self.items[..k].iter().find(|y| y.body == x.body && y.words == x.words) {
                to.insert(x.number, first.number);
            }
        }
        for n in &mut self.nodes {
            n.item = to.get(&n.item).copied().unwrap_or(n.item);
        }
        let here: BTreeSet<usize> = self.nodes.iter().map(|n| n.item).collect();
        self.items.retain(|x| here.contains(&x.number));
    }

    /// the words of every part on the body of this document
    pub(crate) fn words_on<'a>(&'a self, d: &'a Doc) -> impl Iterator<Item = &'a Words> + 'a {
        self.items.iter().filter(|x| Some(x.body) == d.body).map(|x| &x.words)
    }

    // a part with these words on the body of the row: the one that is there, or a new one
    fn item_for(&mut self, row: usize, words: Words) -> usize {
        let body = self.doc_at(row).and_then(|d| d.body).unwrap_or(0);
        if let Some(x) = self.items.iter().find(|x| x.body == body && x.words == words) {
            return x.number;
        }
        let number = lowest(&self.items.iter().map(|x| x.number).collect());
        self.items.push(Item { number, body, words });
        number
    }

    /// a new row has these words, whatever part it got
    pub(super) fn give_words(&mut self, row: usize, words: Words) {
        self.number_bodies();
        self.nodes[row].item = self.item_for(row, words);
    }

    /// what a part is called in the parts list: a library part by what it is, else its first row without the number
    pub(crate) fn designation(&self, i: usize) -> String {
        match self.doc_at(i) {
            Some(Doc { standard: Some(s), library: Some(_), .. }) => s.clone(),
            _ => self.split(self.leader(i)).0,
        }
    }

    /// the KEY of a part: from its content, so the same part has the same key in every project. Of a library part: norm,
    /// model (with every number), material, strength, coating; of an own part its shape instead of norm and model. The article
    /// number and the colour are not in it
    pub(crate) fn key_of(&self, i: usize) -> Option<String> {
        let (d, w) = (self.doc_at(i)?, self.words_of(i));
        let low = |t: &Option<String>| t.as_deref().unwrap_or("").trim().to_lowercase();
        let model = match &d.model {
            Some(m) => format!("{}|{m}", low(&d.norm)),
            None => format!("|{:016x}", shape_mark(d.part.as_ref()?)),
        };
        let text = format!("cadaster part 1|{model}|{}|{}|{}", low(&w.material), low(&w.strength), low(&w.coating));
        Some(format!("{:016x}", fnv(text.as_bytes(), FNV)))
    }

    /// g/cm3 of the part of a row: what was given with it, else that of its material in the library
    fn density_of(&self, i: usize) -> Option<f64> {
        let w = self.words_of(i);
        w.density.or_else(|| self.densities.iter().find(|m| Some(&m.0) == w.material.as_ref()).map(|m| m.1))
    }

    /// the mass of a row in grams: the volume of its body and the density of its part
    pub(crate) fn mass(&self, i: usize) -> Option<f64> {
        Some(self.doc_at(i)?.part.as_ref()?.volume / 1000.0 * self.density_of(i)?).filter(|g| g.is_finite())
    }

    /// what `list` says of the part of a row
    pub(super) fn item_words(&self, i: usize) -> String {
        let Some(x) = self.item_of(i) else { return String::new() };
        let mut s = format!("; part {}", x.number);
        let mut say = |name: &str, v: &Option<String>| s += &v.as_ref().map_or(String::new(), |v| format!("; {name}: {v}"));
        say("material", &x.words.material);
        say("strength", &x.words.strength);
        say("coating", &x.words.coating);
        say("article", &x.words.article);
        if let Some(c) = x.words.color {
            s += &format!("; color #{c:06x}");
        }
        if let Some(g) = self.mass(i) {
            s += &format!("; mass {}", grams(g));
        }
        s
    }

    /// the parts list as text: one line per part. `shown`: only what is shown counts. Tools of other parts are no parts
    pub(crate) fn parts_text(&self, shown: bool) -> String {
        let tools = self.working_rows();
        let (mut lines, mut left, mut empty, mut total, mut unknown) = (vec![], 0, 0, 0.0, 0);
        let mut models = BTreeSet::new();
        let (mut keys, mut copies): (Vec<(String, usize, usize)>, Vec<String>) = (vec![], vec![]);
        for x in &self.items {
            let all = self.places_of_item(x.number);
            let Some(&first) = all.first() else { continue };
            if self.doc_at(first).is_none_or(|d| d.part.is_none()) {
                empty += 1;
                continue;
            }
            let rows: Vec<usize> = all.iter().copied().filter(|i| !tools.contains(i) && (!shown || self.visible(*i))).collect();
            if rows.is_empty() {
                left += 1;
                continue;
            }
            models.insert(x.body);
            let d = self.doc_at(first);
            let norm = d.and_then(|d| d.norm.clone()).filter(|n| !self.designation(first).contains(n.as_str())).map_or(String::new(), |n| format!(", {n}"));
            let said = x.words.text();
            let mass = match self.mass(first) {
                Some(g) => {
                    total += g * rows.len() as f64;
                    format!("{} each, {} together", grams(g), grams(g * rows.len() as f64))
                }
                None => {
                    unknown += 1;
                    String::from(if x.words.material.is_none() { "mass not known: no material" } else { "mass not known: no density for this material" })
                }
            };
            let key = self.key_of(first).unwrap_or_else(|| String::from("-"));
            // (the program says it and links nothing by itself: the owner's rule for his own parts)
            if let Some(k) = keys.iter().find(|k| k.0 == key && k.2 != x.body) {
                copies.push(format!("; note: part {} is an exact copy of part {} (the same key) with a model of its own", x.number, k.1));
            }
            keys.push((key.clone(), x.number, x.body));
            let others = self.items.iter().filter(|y| y.body == x.body).count() - 1;
            let model = match others {
                0 => format!("model {}", x.body),
                n => format!("model {} (shared with {n} other part{})", x.body, if n == 1 { "" } else { "s" }),
            };
            let color = x.words.color.map_or(String::new(), |c| format!("; color #{c:06x}"));
            lines.push(format!(
                "part {}: {} x {}{norm}; {}; {mass}; article {}; {model}; key {}{color}; rows {}",
                x.number,
                rows.len(),
                self.designation(first),
                if said.is_empty() { "material not said" } else { &said },
                x.words.article.as_deref().unwrap_or("not entered"),
                key,
                rows.iter().take(3).map(|&r| self.name_of(r)).collect::<Vec<_>>().join(", ") + &if rows.len() > 3 { format!(" and {} more", rows.len() - 3) } else { String::new() },
            ));
        }
        if lines.is_empty() {
            return String::from("no parts: nothing with a body is there yet");
        }
        let known = if unknown == lines.len() { String::from("not known") } else { grams(total) };
        let mut head = format!("{} part{} on {} model{}; mass together {}", lines.len(), if lines.len() == 1 { "" } else { "s" }, models.len(), if models.len() == 1 { "" } else { "s" }, known);
        if unknown > 0 && unknown < lines.len() {
            head += &format!(" (without {unknown} of unknown mass)");
        }
        if left > 0 {
            head += &format!("; {left} left out: tools of other parts (cut, fuse, common){}", if shown { ", or hidden" } else { "" });
        }
        if empty > 0 {
            head += &format!("; {empty} without a body left out");
        }
        // the same number on two different things: said, not refused
        let mut twice = vec![];
        for (k, x) in self.items.iter().enumerate() {
            let same = |y: &&Item| x.words.article.is_some() && y.words.article == x.words.article;
            twice.extend(self.items[..k].iter().find(same).map(|y| format!("; note: article {} stands on part {} and on part {}", x.words.article.clone().unwrap_or_default(), y.number, x.number)));
        }
        format!("{head}{}{}\n{}", twice.concat(), copies.concat(), lines.join("\n"))
    }

    /// the rows whose body only works on another part (cut, negative, fuse, common), with the members that repeat them: what is
    /// fused into a cover is counted with the cover
    fn working_rows(&self) -> BTreeSet<usize> {
        let mut v = BTreeSet::new();
        for i in 0..self.nodes.len() {
            let Kind::Part(d) = &self.nodes[i].kind else { continue };
            for t in d.combined.iter().filter_map(|c| self.at_label(&c.1)) {
                v.extend(self.twins(t, i));
                v.insert(t);
                // (what is common with an array or an assembly)
                if self.holds_many(t) {
                    v.extend(self.bodies_in(t));
                }
            }
        }
        // (a bolt that is used to cut is still bought)
        v.retain(|&r| !self.doc_at(r).is_some_and(crate::addons::library::protected));
        v
    }

    /// among the parts on one body that would look alike: which one this is, from 0
    pub(crate) fn shade_of(&self, i: usize) -> usize {
        let Some(x) = self.item_of(i).filter(|x| x.words.color.is_none()) else { return 0 };
        let bought = self.doc_at(i).is_some_and(|d| crate::addons::library::kind_of(d).is_some());
        self.items.iter().filter(|y| y.number < x.number && y.body == x.body && y.words.color.is_none() && (bought || y.words.material == x.words.material)).count()
    }
}

// ---------------------------------------------------------------- one body, several rows

impl Project {
    /// a row that is a part of its own whose body lies in this row
    fn sharers(&self, holder: usize) -> Vec<usize> {
        (0..self.nodes.len()).filter(|&i| matches!(self.nodes[i].kind, Kind::Sharer(h) if h == holder)).collect()
    }

    /// why the body of this row cannot be carried by another row: it is cut by others where it stands
    fn stuck(&self, holder: usize) -> Option<String> {
        let d = self.doc_at(holder)?;
        let tool = d.combined.first()?;
        Some(format!("{} carries the model of {} other row(s), and it is cut by, fused or crossed with {} where it stands: another row cannot carry it. Take that back first (combine row \"{0}\"), or change the other rows", self.nodes[holder].name, self.sharers(holder).len(), tool.1))
    }

    /// the body of a row goes to the first sharer that is not in `not`; the others share it there. None: nobody wants it
    fn hand_over(&mut self, holder: usize, not: &BTreeSet<usize>) -> Option<usize> {
        let rows = self.sharers(holder);
        let to = rows.iter().copied().find(|r| !not.contains(r))?;
        let Kind::Part(mut d) = std::mem::replace(&mut self.nodes[holder].kind, Kind::Assembly) else { return None };
        d.name = self.nodes[to].name.clone();
        self.nodes[to].kind = Kind::Part(d);
        for r in rows.into_iter().filter(|r| *r != to) {
            self.nodes[r].kind = Kind::Sharer(to);
        }
        Some(to)
    }

    /// before rows are deleted: a body that others still need goes to one of them
    pub(super) fn hand_over_gone(&mut self, gone: &[bool]) -> Result<(), String> {
        let not: BTreeSet<usize> = (0..gone.len()).filter(|&i| gone[i]).collect();
        let holders: Vec<usize> = not.iter().copied().filter(|&h| self.sharers(h).iter().any(|r| !gone[*r])).collect();
        if let Some(e) = holders.iter().find_map(|&h| self.stuck(h)) {
            return Err(format!("nothing is deleted: {e}"));
        }
        for h in holders {
            self.hand_over(h, &not);
        }
        Ok(())
    }

    /// this row gets a body of its own (a copy of the one it shares): a line of an older file changes one bolt of several,
    /// or one of them is to be printed with another thread
    pub(super) fn own_body(&mut self, i: usize) {
        let (l, h) = (self.leader(i), self.owner(i));
        if l == h && self.sharers(h).is_empty() {
            return;
        }
        let Some(mut d) = self.doc_at(h).cloned() else { return };
        (d.name, d.body) = (self.nodes[l].name.clone(), None);
        if l == h {
            self.hand_over(h, &BTreeSet::new());
        }
        self.nodes[l].kind = Kind::Part(Box::new(d));
    }

    /// the row whose BODY a line changes, when that body is a model of a library that others may share: only lines of older
    /// files do that (typed ones are refused: protect.rs)
    pub(super) fn loosen(&mut self, w: &[&str], canon: &str) {
        let named = |p: &Project, r: Option<&str>| r.and_then(|r| p.find(r).ok());
        let of_word = |p: &Project, n: &str| pairs::word_value(canon, n).and_then(|r| p.find(r.trim_matches('"')).ok());
        let row = match w.first().copied() {
            Some("cut" | "fuse" | "common") => named(self, w.get(1).copied()),
            Some("combine") => named(self, w.get(1).copied()).filter(|&i| self.doc_at(i).is_some_and(|d| !d.combined.is_empty())),
            Some("mirror" | "lay") => named(self, w.get(2).copied()).filter(|_| w.get(3) != Some(&"copy")),
            Some("standard" | "threadform") => of_word(self, "row"),
            Some("negative") => of_word(self, "of"),
            Some("shiftface") => of_word(self, "row"),
            Some("thread" | "hole" | "fillet" | "chamfer" | "deface" | "history" | "edit" | "flange" | "sheet.flange") => Some(self.part).filter(|_| self.has_part()),
            Some("revolve") if self.sketch_open() && self.tied(self.open).is_none() && matches!(w.get(1), Some(&"add" | &"cut")) => self.turn_target(),
            Some("extrude" | "revolve" | "helix" | "sheet" | "conecut") => if self.sketch_open() { self.tied(self.open) } else { Some(self.part).filter(|_| self.has_part()) },
            _ => None,
        };
        if let Some(i) = row.filter(|&i| self.doc_at(i).is_some_and(|d| d.model.is_some())) {
            self.own_body(i);
        }
    }

    /// `library.part ...`: a part of a library. A model that is in the project already is not built again: the row shares it
    pub(super) fn library_part(&mut self, w: &[&str], canon: &str, exact: bool, place: &str) -> Result<String, String> {
        let words = Words::of_line(canon)?;
        let mut line = crate::addons::library::read_line(w)?;
        if let Some(n) = pairs::word_value(canon, "norm") {
            line.norm = bare(&n);
        }
        let there = self.holder_of(&line.model).filter(|_| line.shared);
        let (name, says, kind) = match there {
            Some(h) => {
                let name = match line.wish.clone() {
                    Some(n) => self.given(&n, exact, None),
                    None => self.numbered(&line.label, &[]),
                };
                if let Kind::Part(d) = &mut self.nodes[h].kind {
                    d.made_from = d.made_from.take().or(line.made_from.clone());
                }
                // (the colours of the palette go on as when every row had a body of its own)
                self.tints += 1;
                (name, line.says, Kind::Sharer(h))
            }
            None => {
                let (mut doc, says) = crate::addons::library::make(w, self.height, self.quality, |label, wish| match wish {
                    Some(n) => self.given(&n, exact, None),
                    None => self.numbered(label, &[]),
                })?;
                if line.shared {
                    (doc.model, doc.norm) = (Some(line.model.clone()), Some(line.norm.clone()).filter(|n| !n.is_empty()));
                }
                (doc.name.clone(), says, Kind::Part(Box::new(doc)))
            }
        };
        self.nodes.push(Node { name: name.clone(), parent: self.home, kind, shown: true, shift: [0.0; 3], turn: ID, fixed: None, joined: vec![], folder: true, item: 0 });
        let i = self.nodes.len() - 1;
        (self.part, self.open) = (i, NONE);
        self.give_words(i, words.clone());
        let volume = self.doc_at(i).and_then(|d| d.part.as_ref()).map_or(0.0, |p| p.volume);
        let what = if line.shared { "standard" } else { "stock" };
        let said = if words.text().is_empty() { String::new() } else { format!("{}; ", words.text()) };
        let model = there.map_or(String::new(), |h| format!("; the same model as {}", self.name_of(h)));
        Ok(format!("new {what} part {name} {place}: {volume:.3} mm3; {said}{says}{model}"))
    }

    /// the row that carries this model of a library
    fn holder_of(&self, model: &str) -> Option<usize> {
        (0..self.nodes.len()).find(|&i| matches!(&self.nodes[i].kind, Kind::Part(d) if d.model.as_deref() == Some(model)))
    }
}

// ---------------------------------------------------------------- part set

impl Project {
    /// the row whose part a line changes: an array gives its first one
    fn part_row(&self, i: usize, word: &str) -> Result<usize, String> {
        let name = &self.nodes[i].name;
        if let Some((a, n)) = self.member_of(i) {
            return Err(format!("{word}: {name} is member {n} of {}: all members are the part of the first one. Name the array, or take it apart (array row \"{0}\" apart)", self.nodes[a].name));
        }
        match &self.nodes[i].kind {
            Kind::Array(a) => self.part_row(self.at_label(&a.source).ok_or(format!("{word}: {name} has no first one"))?, word),
            Kind::Assembly => Err(format!("{word}: {name} is an assembly: name the parts in it")),
            Kind::Mesh(_) => Err(format!("{word}: {name} is a mesh for reference, not a part")),
            _ if self.is_sketch(i) => Err(format!("{word}: {name} is a sketch, not a part")),
            _ => Ok(i),
        }
    }

    /// these rows are to become another part, the other instances of the same part are not: what is an instance of a row
    /// that changes and stays itself gets a leader of its own. Gives the rows that say what they are
    fn set_apart(&mut self, asked: &BTreeSet<usize>) -> BTreeSet<usize> {
        // an instance whose row changes too follows that row
        let mut rows: BTreeSet<usize> = asked.iter().copied().filter(|&r| !matches!(self.nodes[r].kind, Kind::Instance(s) if asked.contains(&s))).collect();
        for &r in &rows {
            if let Kind::Instance(s) = self.nodes[r].kind {
                self.nodes[r].item = self.nodes[s].item;
                self.nodes[r].kind = Kind::Sharer(self.owner(s));
            }
        }
        for &r in &rows {
            // (members of arrays are made anew from the first one: sync_arrays)
            let stay: Vec<usize> = (0..self.nodes.len()).filter(|&x| matches!(self.nodes[x].kind, Kind::Instance(s) if s == r) && self.member_of(x).is_none() && !asked.contains(&x)).collect();
            let Some(&first) = stay.first() else { continue };
            self.nodes[first].item = self.nodes[r].item;
            self.nodes[first].kind = Kind::Sharer(self.owner(r));
            for &x in &stay[1..] {
                self.nodes[x].kind = Kind::Instance(first);
            }
        }
        rows.retain(|&r| matches!(self.nodes[r].kind, Kind::Part(_) | Kind::Sharer(_)));
        rows
    }

    /// other words for the part of these rows (each says itself what it is). When it stands elsewhere too, they get a part of
    /// their own on the same body
    fn change_words(&mut self, rows: &BTreeSet<usize>, change: &Change) -> Result<Vec<(usize, usize, bool)>, String> {
        let olds: BTreeSet<usize> = rows.iter().map(|&r| self.nodes[r].item).collect();
        let mut out = vec![];
        for old in olds {
            let words = {
                let mut w = self.items.iter().find(|x| x.number == old).map(|x| x.words.clone()).unwrap_or_default();
                w.change(change)?;
                w
            };
            let all = self.rows_of_item(old);
            if all.iter().all(|r| rows.contains(r)) {
                if let Some(x) = self.items.iter_mut().find(|x| x.number == old) {
                    x.words = words;
                }
                out.push((old, old, false));
                continue;
            }
            let mine: Vec<usize> = all.into_iter().filter(|r| rows.contains(r)).collect();
            let new = self.item_for(mine[0], words);
            mine.iter().for_each(|&r| self.nodes[r].item = new);
            out.push((old, new, true));
        }
        Ok(out)
    }

    /// `material` and `color` as the log has always kept them: the part of the row and of all its instances; other rows of
    /// the same part (other bolts of the same model) keep theirs
    pub(super) fn words_of_row(&mut self, word: &str, canon: &str) -> Result<String, String> {
        let word = if word == "color" { "color" } else { "material" };
        let row = pairs::word_value(canon, "row").ok_or("there is no part: make one first (part)")?;
        let i = self.part_row_loose(self.find(row.trim_matches('"'))?);
        if !matches!(self.nodes[i].kind, Kind::Part(_) | Kind::Sharer(_)) || self.is_sketch(i) {
            return Err(format!("{word}: {} is not a part", self.nodes[i].name));
        }
        let off = pairs::has_word(canon, "off");
        let value = if off { None } else { Some(pairs::word_value(canon, if word == "color" { "hex" } else { "name" }).ok_or(format!("{word}: the value is missing"))?.trim_matches('"').to_string()) };
        self.sync_items();
        self.change_words(&BTreeSet::from([i]), &vec![(word, value.clone())])?;
        let bought = self.doc_at(i).is_some_and(|d| d.standard.is_some());
        Ok(match (word, value) {
            ("material", Some(m)) => format!("material: {m}"),
            ("material", None) => String::from("no material"),
            (_, Some(_)) => format!("color #{:06x} (it wins over the color of the material)", self.words_of(i).color.unwrap_or(0)),
            _ => String::from(if bought { "the part takes the color of the parts of its library again" } else { "the part takes the color of its material again" }),
        })
    }

    fn part_row_loose(&self, i: usize) -> usize {
        let at = self.leader(i);
        self.part_row(at, "part").unwrap_or(at)
    }

    /// a line of the history of a saved part that is one of its words (`Words::lines`); None: another line
    pub(super) fn history_words(&mut self, line: &str) -> Option<Result<String, String>> {
        let t = pairs::tokens(line);
        let word = *WORDS.iter().find(|w| t.first().is_some_and(|x| x == *w))?;
        let skip = 1 + usize::from(matches!(t.get(1).map(String::as_str), Some("name" | "hex")));
        let value = t[skip.min(t.len())..].iter().map(|w| bare(w)).collect::<Vec<_>>().join(" ");
        let (at, change) = (self.leader(self.part), vec![(word, Some(value.clone()).filter(|v| v != "off" && !v.is_empty()))]);
        self.sync_items();
        Some(self.change_words(&BTreeSet::from([at]), &change).map(|_| format!("{word}: {value}")))
    }

    /// the lines that make the part of a row by itself: its history and its words
    pub(crate) fn part_lines(&self, i: usize) -> Vec<String> {
        let mut v = self.doc_at(i).map(|d| d.history().to_vec()).unwrap_or_default();
        v.extend(self.words_of(i).lines());
        v
    }

    /// a line `material`, `color` typed now for some instances of a part only: the line that gives them a part of their own
    /// (setting parts.on_one = split); every other line as it is. And the numbers of parts in a line become rows
    pub(super) fn part_form(&self, canon: &str) -> Result<(String, Option<String>), String> {
        let word = canon.split_whitespace().next().unwrap_or("");
        let named = |n: &str| -> Result<usize, String> {
            let n: usize = n.parse().map_err(|_| format!("part takes the number of a part (the word parts lists them), not {n}"))?;
            self.rows_of_item(n).first().copied().ok_or(format!("there is no part {n}: the word parts lists them"))
        };
        if word == "replace" {
            let mut r = Replace::read(&pairs::tokens(canon)[1..])?;
            if let Some(p) = r.part.take() {
                (r.rows, r.all) = (vec![self.nodes[named(&p)?].name.clone()], true);
            }
            if let Some(n) = r.with.strip_prefix("part ") {
                r.with = format!("row {}", self.name_of(named(n.trim())?));
            }
            return Ok((r.line(), None));
        }
        if canon.starts_with("part set ") {
            if let Some(n) = pairs::parse(&FORM_SET, &pairs::tokens(canon)[2..])?.one("part").map(String::from) {
                let row = self.name_of(named(&n)?);
                return Ok((canon.replacen(&format!("part set part {n}"), &format!("part set row {row} all"), 1), None));
            }
            return Ok((canon.to_string(), None));
        }
        if !matches!(word, "material" | "color") || self.replaying || !self.split_one {
            return Ok((canon.to_string(), None));
        }
        let rows: Vec<usize> = pairs::split_rows(canon).iter().filter_map(|l| self.find(pairs::word_value(l, "row")?.trim_matches('"')).ok()).collect();
        let named: BTreeSet<usize> = rows.iter().copied().collect();
        // is one of them an instance beside others that are not named?
        let beside = |i: usize| self.item_of(i).is_some_and(|x| self.places_of_item(x.number).iter().any(|r| !named.contains(r) && self.member_of(*r).is_none()));
        if self.member_of(rows.first().copied().unwrap_or(0)).is_none() && !rows.iter().any(|&i| self.is_place(i) && beside(i)) {
            return Ok((canon.to_string(), None));
        }
        let off = pairs::has_word(canon, "off");
        let value = if off { Some(String::from("off")) } else { pairs::word_value(canon, if word == "color" { "hex" } else { "name" }) };
        let labels: Vec<String> = rows.iter().map(|&i| self.nodes[i].name.clone()).collect();
        Ok((format!("part set row {} {word} {}", quoted(&labels), value.unwrap_or_default()), None))
    }

    /// `part set ...`
    pub(super) fn part_set(&mut self, canon: &str) -> Result<String, String> {
        let p = pairs::parse(&FORM_SET, &pairs::tokens(canon)[2..])?;
        let change: Change = WORDS.iter().filter_map(|n| p.get(n).map(|v| (*n, Some(v.iter().map(|w| bare(w)).collect::<Vec<_>>().join(" ")).filter(|t| t != "off")))).collect();
        let mut test = Words::default();
        test.change(&change)?;
        self.sync_items();
        let mut rows = BTreeSet::new();
        for v in p.items.iter().filter(|i| i.0 == "row") {
            for r in row_names(&v.1) {
                rows.insert(self.part_row(self.find(&r)?, "part set")?);
            }
        }
        if p.has("all") {
            let numbers: BTreeSet<usize> = rows.iter().filter_map(|&r| self.item_of(r)).map(|x| x.number).collect();
            rows = numbers.into_iter().flat_map(|n| self.rows_of_item(n)).collect();
        } else {
            rows = self.set_apart(&rows);
        }
        let label = rows.iter().next().map(|&r| self.nodes[r].name.clone()).unwrap_or_default();
        let done = self.change_words(&rows, &change)?;
        // (the numbers after equal parts have fallen together)
        self.sync_arrays();
        self.sync_items();
        let at = self.at_label(&label).ok_or("the row is gone")?;
        let Some(x) = self.item_of(at) else { return Err(String::from("there is no part")) };
        let text = if x.words.text().is_empty() { String::from("material not said") } else { x.words.text() };
        let n = self.places_of_item(x.number).len();
        let mut said = format!("part {}: {}, {text}, article {}: {n} instance{}", x.number, self.designation(at), x.words.article.as_deref().unwrap_or("not entered"), if n == 1 { "" } else { "s" });
        if done.len() > 1 {
            said = format!("{} parts changed; the first: {said}", done.len());
        }
        for (old, _, _) in done.iter().filter(|d| d.2) {
            let left = self.places_of_item(*old).len();
            if left > 0 && *old != x.number {
                said += &format!("; a part of its own on the same model: part {old} keeps {left} instance{} (for all of them: part set part {old} ...)", if left == 1 { "" } else { "s" });
            }
        }
        Ok(said)
    }
}

// ---------------------------------------------------------------- replace

impl Project {
    /// `replace ...`: the rows stay where they are and are another part from now on
    pub(super) fn replace_run(&mut self, canon: &str) -> Result<String, String> {
        let ask = Replace::read(&pairs::tokens(canon)[1..])?;
        self.sync_items();
        let mut rows = BTreeSet::new();
        for r in &ask.rows {
            rows.insert(self.part_row(self.find(r)?, "replace")?);
        }
        if ask.all {
            let numbers: BTreeSet<usize> = rows.iter().filter_map(|&r| self.item_of(r)).map(|x| x.number).collect();
            rows = numbers.into_iter().flat_map(|n| self.places_of_item(n)).filter(|&r| self.member_of(r).is_none()).collect();
        }
        for r in &ask.except {
            let i = self.find(r)?;
            if let Some((a, n)) = self.member_of(i) {
                return Err(format!("replace: except {r}: that is member {n} of {}: all members are one part. Take the array apart first, or leave the whole array out (except \"{0}\")", self.nodes[a].name));
            }
            rows.remove(&self.part_row(i, "replace")?);
        }
        if rows.is_empty() {
            return Err(String::from("replace: no row is left to replace"));
        }
        // what comes: a part of the project, or one of a library
        enum New {
            Row(usize),
            Made(Box<Doc>, Words),
        }
        let with = pairs::tokens(&ask.with);
        let new = match with.first().map(String::as_str) {
            Some("row") => {
                let r = self.find(&row_names(&with[1..]).join(" "))?;
                New::Row(self.leader(self.part_row(self.leader(r), "replace")?))
            }
            Some(w) if w.contains('.') => {
                let norm = pairs::normalize(&ask.with, &self.pair_ctx())?.ok_or("replace: the command after with cannot be read")?;
                let t: Vec<String> = pairs::tokens(&norm.pos).iter().map(|x| bare(x)).collect();
                if t.first().map(String::as_str) != Some("library.part") {
                    return Err(format!("replace: {w} makes no part of a library: after with stands part <number>, or a command that makes such a part (fasteners.bolt size M10 length 40)"));
                }
                let t: Vec<&str> = t[1..].iter().map(String::as_str).collect();
                let (mut line, words) = (crate::addons::library::read_line(&t)?, Words::of_line(&norm.canon)?);
                if let Some(n) = pairs::word_value(&norm.canon, "norm") {
                    line.norm = bare(&n);
                }
                match self.holder_of(&line.model) {
                    Some(h) if line.shared => {
                        // a part that is there, or a new one on the model that is there
                        let had = self.item_for(h, words.clone());
                        match self.rows_of_item(had).first() {
                            Some(&r) => New::Row(r),
                            None => return self.replace_words(rows, h, had),
                        }
                    }
                    _ => {
                        let (mut doc, _) = crate::addons::library::make(&t, self.height, self.quality, |label, _| label.to_string())?;
                        if line.shared {
                            (doc.model, doc.norm) = (Some(line.model), Some(line.norm).filter(|n| !n.is_empty()));
                        }
                        New::Made(Box::new(doc), words)
                    }
                }
            }
            _ => return Err(format!("replace: after with stands part <number>, or a command that makes a part of a library. Example: {REPLACE_EXAMPLE}")),
        };
        match new {
            New::Row(r) => {
                let item = self.nodes[r].item;
                self.replace_words(rows, self.owner(r), item)
            }
            New::Made(doc, words) => {
                self.may_go(&rows, None)?;
                let rows = self.set_apart(&rows);
                let olds = self.old_names(&rows);
                let first = *rows.iter().next().ok_or("replace: no row")?;
                self.hand_over(first, &rows);
                let mut doc = doc;
                doc.name = self.nodes[first].name.clone();
                self.nodes[first].kind = Kind::Part(doc);
                self.give_words(first, words);
                let item = self.nodes[first].item;
                self.put_on(&rows, first, item);
                Ok(self.replaced(&rows, olds))
            }
        }
    }

    // every body whose carrier goes to another model can be carried by the rows that stay
    fn may_go(&self, rows: &BTreeSet<usize>, new: Option<usize>) -> Result<(), String> {
        for &r in rows {
            if new != Some(self.owner(r)) && self.owner(r) == r && (self.sharers(r).iter().any(|x| !rows.contains(x)) || (0..self.nodes.len()).any(|x| matches!(self.nodes[x].kind, Kind::Instance(s) if s == r) && !rows.contains(&x) && self.member_of(x).is_none())) {
                if let Some(e) = self.stuck(r) {
                    return Err(format!("replace: {e}. Nothing is changed"));
                }
            }
        }
        Ok(())
    }

    // the rows become the part `item` whose body lies in row h
    fn replace_words(&mut self, rows: BTreeSet<usize>, h: usize, item: usize) -> Result<String, String> {
        if rows.iter().all(|&r| self.item_of(r).is_some_and(|x| x.number == item)) {
            return Err(String::from("replace: that is the part they are already"));
        }
        self.may_go(&rows, Some(h))?;
        let rows = self.set_apart(&rows);
        let olds = self.old_names(&rows);
        self.put_on(&rows, h, item);
        Ok(self.replaced(&rows, olds))
    }

    // `rows` share the body of row h (whose own row may be among them) and are the part `item`
    fn put_on(&mut self, rows: &BTreeSet<usize>, h: usize, item: usize) {
        let others: BTreeSet<usize> = rows.iter().copied().filter(|&r| self.owner(r) != h).collect();
        for &r in &others {
            // (the body it carried is still needed by rows that stay)
            self.hand_over(r, &others);
        }
        for &r in &others {
            self.nodes[r].kind = Kind::Sharer(h);
        }
        rows.iter().for_each(|&r| self.nodes[r].item = item);
    }

    // the rows and what they are called as parts, before they become another one
    fn old_names(&self, rows: &BTreeSet<usize>) -> Vec<(usize, String)> {
        rows.iter().map(|&r| (r, self.designation(r))).collect()
    }

    // rows that were called after their part are called after the new one; and what is said
    fn replaced(&mut self, rows: &BTreeSet<usize>, olds: Vec<(usize, String)>) -> String {
        let was: BTreeSet<String> = olds.iter().map(|o| o.1.clone()).collect();
        for (r, old) in olds {
            let new = self.designation(r);
            let (name, _) = self.split(r);
            if name != old || new == old || self.doc_at(r).is_none_or(|d| d.library.is_none()) {
                continue;
            }
            let before = self.nodes[r].name.clone();
            let label = self.numbered(&new, &[]);
            self.names.remove(&before);
            self.relabel(r, label);
            // its instances, those in arrays too, are called after it
            let (_, under) = self.split(r);
            for x in (0..self.nodes.len()).filter(|&x| matches!(self.nodes[x].kind, Kind::Instance(s) if s == r)).collect::<Vec<_>>() {
                if self.split(x).0 == old {
                    let label = self.numbered(&new, &under);
                    let before = self.nodes[x].name.clone();
                    self.names.remove(&before);
                    self.relabel(x, label);
                }
            }
        }
        if self.has_part() {
            self.part = self.workable(self.part);
        }
        self.sync_arrays();
        self.sync_items();
        let first = rows.iter().next().copied().unwrap_or(0);
        let x = self.item_of(first).cloned().unwrap_or_default();
        let text = x.words.text();
        let n = self.places_of_item(x.number).len();
        format!(
            "{} -> {}{}: part {}, {n} instance{} now; {} replaced: {}{}; they stay where they were{}",
            was.into_iter().collect::<Vec<_>>().join(", "),
            self.designation(first),
            if text.is_empty() { String::new() } else { format!(" ({text})") },
            x.number,
            if n == 1 { "" } else { "s" },
            rows.len(),
            rows.iter().take(6).map(|&r| self.name_of(r)).collect::<Vec<_>>().join(", "),
            if rows.len() > 6 { " ..." } else { "" },
            if self.doc_at(first).is_some_and(|d| d.negative.is_some()) { ", their holes are those of the new part" } else { "" },
        )
    }
}
