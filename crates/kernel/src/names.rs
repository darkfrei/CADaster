// numbers and marks of faces, edges and vertices through changes (the rules of
// docs/spec-part-elements.md, sections 4 and 5). Not geometry: everything follows from the
// `Source` lists of a `Change`.
//
// - A number counts inside the part; faces, edges and vertices share one row of numbers (as the
//   entities of a STEP file do). What a change does not touch keeps its number, a new thing takes
//   the lowest free one, freed numbers are used again.
// - A mark is a random 64-bit number that links hold on to: kept as long as the thing lives, a
//   fresh one for a new thing, for a thing derived from another (a mirror image, a copy, a piece
//   cut off) the mark of its source with a few of the lower 16 bits changed.
// - What is made AGAIN (the same operation run anew) gets back the name it had, matched by role.

use crate::local::{Change, Source};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name {
    pub number: u64,
    pub mark: u64,
}

/// the names of a body: one per face, edge and vertex, by index
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Names {
    pub faces: Vec<Name>,
    pub edges: Vec<Name>,
    pub vertices: Vec<Name>,
}

/// what the second body of a change is
#[derive(Clone, Copy, Debug)]
pub enum ToolNames<'a> {
    /// a shape made for this operation (a pocket, a stud, a hole): what it leaves is new
    Shape,
    /// another part that is joined: its things keep their names; only what clashes changes
    Part(&'a Names),
    /// the mirror image or a copy of a body with these names (thing i the image of thing i)
    Image(&'a Names),
}

// which of the three kinds a thing is
type Kind = u8;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Role {
    // (index in the tool, or the mark of the source)
    Tool(u64),
    Meet(u64, u64),
    Pierce(u64, u64),
    Pierced(u64, u64),
    Piece(u64),
}

/// what one run of an operation made, by role; to be kept with the operation and handed to its
/// next run
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Roles {
    made: HashMap<(Kind, Role), Vec<Name>>,
    // source and image, for looking from either side
    pairs: Vec<(Kind, Name, Name)>,
}

struct Giver<'r> {
    numbers: HashSet<u64>,
    marks: HashSet<u64>,
    next: u64,
    random: &'r mut dyn FnMut() -> u64,
}

impl Giver<'_> {
    fn free(&mut self) -> u64 {
        while self.numbers.contains(&self.next) {
            self.next += 1;
        }
        self.numbers.insert(self.next);
        self.next
    }
    fn fresh(&mut self) -> u64 {
        loop {
            let m = (self.random)();
            if m != 0 && self.marks.insert(m) {
                return m;
            }
        }
    }
    // a relative of `mark`: three of the lower 16 bits changed; more only when all such are taken
    fn relative(&mut self, mark: u64) -> u64 {
        for bits in 3..=int!(samples.grid.solids_least, u32) {
            for _ in 0..int!(samples.grid.solids_relative) {
                let mut flip = 0u64;
                let mut r = (self.random)();
                while flip.count_ones() < bits {
                    flip |= 1 << (r & 15);
                    r >>= 4;
                    if r == 0 {
                        r = (self.random)();
                    }
                }
                let m = mark ^ flip;
                if m != 0 && self.marks.insert(m) {
                    return m;
                }
            }
        }
        self.fresh()
    }
    // a name that is known already: as it is when nothing in the part has it
    fn take(&mut self, n: Name) -> Option<Name> {
        if n.number == 0 || self.numbers.contains(&n.number) || self.marks.contains(&n.mark) {
            return None;
        }
        self.numbers.insert(n.number);
        self.marks.insert(n.mark);
        Some(n)
    }
}

impl Names {
    /// names for a body as it is read or first built. `numbers`: what it has already (the numbers
    /// of the file for faces, edges, vertices; 0 or a double: none), else the lowest free ones
    pub fn new(numbers: [&[u64]; 3], random: &mut dyn FnMut() -> u64) -> Names {
        let given: HashSet<u64> = numbers.iter().flat_map(|l| l.iter().copied()).filter(|n| *n > 0).collect();
        let mut g = Giver { numbers: given.clone(), marks: HashSet::new(), next: 1, random };
        let mut left = given;
        let mut out = numbers.iter().map(|l| {
            l.iter()
                .map(|n| Name { number: if left.remove(n) { *n } else { g.free() }, mark: g.fresh() })
                .collect::<Vec<Name>>()
        });
        let mut take = || out.next().unwrap_or_default();
        Names { faces: take(), edges: take(), vertices: take() }
    }

    fn kinds(&self) -> [&[Name]; 3] {
        [&self.faces, &self.edges, &self.vertices]
    }

    /// the names after a change. `self` are those of the old body, `tool` says what the other
    /// body was. `last`: the roles of the same operation's earlier run, if there was one: what it
    /// made then gets the same names again. Also gives the roles of this run. `random` is asked
    /// for 64 random bits at a time.
    pub fn after(&self, change: &Change, tool: ToolNames, last: Option<&Roles>, random: &mut dyn FnMut() -> u64) -> (Names, Roles) {
        let old = self.kinds();
        let sources: [&[Source]; 3] = [&change.faces, &change.edges, &change.vertices];
        let theirs = match tool {
            ToolNames::Shape => None,
            ToolNames::Part(n) | ToolNames::Image(n) => Some(n.kinds()),
        };
        let mut g = Giver { numbers: HashSet::new(), marks: HashSet::new(), next: 1, random };
        let mut out: [Vec<Option<Name>>; 3] = std::array::from_fn(|k| vec![None; sources[k].len()]);
        // first what was there: the first piece of a thing is the thing
        for k in 0..3 {
            let mut had = HashSet::new();
            for (i, s) in sources[k].iter().enumerate() {
                if let Source::Old(o) = s {
                    if had.insert(*o) {
                        out[k][i] = old[k].get(*o as usize).and_then(|n| g.take(*n));
                    }
                }
            }
        }
        let mark = |k: usize, i: u32| old[k].get(i as usize).map_or(i as u64, |n| n.mark);
        let other = |k: usize, i: u32| theirs.and_then(|t| t[k].get(i as usize).copied());
        let their = |k: usize, i: u32| other(k, i).map_or(i as u64, |n| n.mark);
        let role = |k: usize, s: Source| match s {
            Source::Old(i) => Role::Piece(mark(k, i)),
            Source::Tool(i) => Role::Tool(their(k, i)),
            Source::Meet { old, tool } => Role::Meet(mark(0, old), their(0, tool)),
            Source::Pierce { edge, face } => Role::Pierce(mark(1, edge), their(0, face)),
            Source::Pierced { face, edge } => Role::Pierced(mark(0, face), their(1, edge)),
        };
        // then what has a name to come back to: from the last run, or its own in the other part
        let mut nth: HashMap<(Kind, Role), usize> = HashMap::new();
        let mut place: [Vec<usize>; 3] = std::array::from_fn(|k| vec![0; sources[k].len()]);
        for k in 0..3 {
            for (i, s) in sources[k].iter().enumerate() {
                if out[k][i].is_some() {
                    continue;
                }
                let r = (k as Kind, role(k, *s));
                let n = nth.entry(r).or_default();
                place[k][i] = *n;
                *n += 1;
                let first = place[k][i] == 0;
                let mut back = last.and_then(|l| l.made.get(&r)).and_then(|l| l.get(place[k][i])).copied();
                if let (None, true, ToolNames::Image(_), Source::Tool(t)) = (back, first, tool, *s) {
                    // the source may have been the image before
                    let m = their(k, t);
                    back = last.and_then(|l| {
                        l.pairs.iter().find_map(|(q, a, b)| if *q != k as Kind { None } else if b.mark == m { Some(*a) } else if a.mark == m { Some(*b) } else { None })
                    });
                }
                if let (None, true, ToolNames::Part(_), Source::Tool(t)) = (back, first, tool, *s) {
                    back = other(k, t);
                }
                out[k][i] = back.and_then(|n| g.take(n));
            }
        }
        // then the new ones
        let mut roles = Roles::default();
        let mut done: [Vec<Name>; 3] = Default::default();
        for k in 0..3 {
            for (i, s) in sources[k].iter().enumerate() {
                let name = match out[k][i] {
                    Some(n) => n,
                    None => {
                        let number = g.free();
                        let mark = match (*s, tool) {
                            (Source::Old(o), _) if old[k].get(o as usize).is_some() => g.relative(mark(k, o)),
                            (Source::Tool(t), ToolNames::Part(_)) => {
                                // only what clashes changes: the mark stays when it is free
                                let m = their(k, t);
                                if place[k][i] == 0 && g.marks.insert(m) { m } else { g.relative(m) }
                            }
                            (Source::Tool(t), ToolNames::Image(_)) => g.relative(their(k, t)),
                            _ => g.fresh(),
                        };
                        Name { number, mark }
                    }
                };
                done[k].push(name);
                let whole = matches!(s, Source::Old(o) if old[k].get(*o as usize) == Some(&name));
                if !whole {
                    roles.made.entry((k as Kind, role(k, *s))).or_default().push(name);
                }
                if let (Source::Tool(t), ToolNames::Image(_), 0) = (*s, tool, place[k][i]) {
                    if let Some(n) = other(k, t) {
                        roles.pairs.push((k as Kind, n, name));
                    }
                }
            }
        }
        let [faces, edges, vertices] = done;
        (Names { faces, edges, vertices }, roles)
    }
}
