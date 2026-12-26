// THE SAME WORK IS DONE ONCE. A part is made anew from its first step after every line that changes it: the housing that is cut by
// seven tools in seven lines was cut 1 + 2 + ... + 7 = 28 times. Here the answers are kept: the body before, the tool, and what came out.
//
//   combined_once   combining.rs `combined`, with its checks
//   pulled_once     model.rs `pull_piece`
//   cut_once        combining.rs `at_once`: many tools in one pass. A list that only grew at its end goes on from the answer before
//
// and fillet.rs keeps fillets and chamfers in the same way. Bodies are compared number for number, so an answer is never that of
// another question. A body that stands in several answers is held once.
//
// All answers of this thread go as a whole from one thread to another (`take`, `give`: building.rs makes a project beside the window), and
// into the copy of the working project (`put`, `cold`: home_copy.rs). There they are read when the first of them is asked for: a start does
// not wait for them.
use crate::inner::{In, Inner, Out};
use cadaster_kernel::zero::{joined_again, Joined as Gaps};
use cadaster_kernel::Body;
use std::cell::RefCell;
use std::collections::VecDeque;
use std::sync::Arc;

/// answers of one kind that are kept
const KEPT: usize = 32;

#[derive(Clone)]
struct Joined {
    a: Arc<Body>,
    tool: Arc<Body>,
    /// c cut, f fuse, m common; was it checked, was the general way open
    how: (char, bool, bool),
    quality: [f64; 2],
    made: Result<(Arc<Body>, bool), String>,
    /// the numbers it was found with (numbers_file.rs `table_now`), and what was joined below the precision of zero
    with: (usize, Gaps),
}

#[derive(Clone)]
struct Pulled {
    a: Arc<Body>,
    piece: Arc<Body>,
    cut: bool,
    made: Result<Arc<Body>, String>,
    with: (usize, Gaps),
}

/// what many tools in one pass made of a body (`at_once`)
#[derive(Clone)]
pub(crate) struct Many {
    a: Arc<Body>,
    tools: Vec<Arc<Body>>,
    near: bool,
    /// c cut, f fuse, m common (one tool)
    how: char,
    pub made: Arc<Body>,
    /// the tools that could not be cut in this way
    pub left: Vec<usize>,
    /// those that were, and of which no face is in the body
    pub idle: Vec<usize>,
    with: (usize, Gaps),
}
/// such answers that are kept (each holds all its tools)
const KEPT_MANY: usize = 12;

/// all answers of a thread
#[derive(Default)]
pub(crate) struct Answers {
    joined: VecDeque<Joined>,
    pulled: VecDeque<Pulled>,
    many: VecDeque<Many>,
    edges: crate::fillet::Answers,
}

thread_local! {
    static MINE: RefCell<Answers> = RefCell::new(Answers::default());
    /// answers that lie in a file and were not read yet
    static COLD: RefCell<Option<Arc<Vec<u8>>>> = const { RefCell::new(None) };
}

impl Answers {
    // a body that is in one of the answers already is not held twice
    fn share(&self, b: &Body) -> Arc<Body> {
        let joined = self.joined.iter().flat_map(|j| [Some(&j.a), Some(&j.tool), j.made.as_ref().ok().map(|m| &m.0)]);
        let pulled = self.pulled.iter().flat_map(|j| [Some(&j.a), Some(&j.piece), j.made.as_ref().ok()]);
        let many = self.many.iter().flat_map(|j| [&j.a, &j.made].into_iter().chain(&j.tools).map(Some));
        let same = joined.chain(pulled).chain(many).flatten().find(|k| ***k == *b).cloned();
        same.unwrap_or_else(|| Arc::new(b.clone()))
    }
}

pub(crate) fn combined_once(a: &Body, tool: &Body, how: char, checked: bool, quality: [f64; 2], general: bool) -> Result<(Body, bool), String> {
    warm();
    let key = (how, checked, general);
    let table = crate::numbers_file::table_now();
    let known = MINE.with_borrow(|m| m.joined.iter().find(|j| j.how == key && j.with.0 == table && j.quality == quality && *j.tool == *tool && *j.a == *a).map(|j| (j.made.clone(), j.with.1)));
    if let Some((made, gaps)) = known {
        joined_again(gaps);
        return made.map(|(b, g)| ((*b).clone(), g));
    }
    let (made, gaps) = crate::combining::joining(|| crate::combining::combined(a, tool, how, checked, quality, general));
    MINE.with_borrow_mut(|m| {
        let (a, tool) = (m.share(a), m.share(tool));
        let made = made.as_ref().map(|(b, g)| (m.share(b), *g)).map_err(String::clone);
        m.joined.push_front(Joined { a, tool, how: key, quality, made, with: (table, gaps) });
        m.joined.truncate(KEPT);
    });
    made
}

pub(crate) fn pulled_once(a: &Body, piece: &Body, cut: bool) -> Result<Body, String> {
    warm();
    let table = crate::numbers_file::table_now();
    let known = MINE.with_borrow(|m| m.pulled.iter().find(|j| j.cut == cut && j.with.0 == table && *j.piece == *piece && *j.a == *a).map(|j| (j.made.clone(), j.with.1)));
    if let Some((made, gaps)) = known {
        joined_again(gaps);
        return made.map(|b| (*b).clone());
    }
    let (made, gaps) = crate::combining::joining(|| crate::model::pull_piece(a, piece, cut));
    MINE.with_borrow_mut(|m| {
        let (a, piece) = (m.share(a), m.share(piece));
        let made = made.as_ref().map(|b| m.share(b)).map_err(String::clone);
        m.pulled.push_front(Pulled { a, piece, cut, made, with: (table, gaps) });
        m.pulled.truncate(KEPT);
    });
    made
}

/// the body without the tools (`kernel::cut_all`), as far as they can be cut in one pass
pub(crate) fn cut_once(a: &Body, tools: &[Body], how: char) -> Many {
    warm();
    let near = crate::combining::proof() == cadaster_kernel::Proof::Near;
    let table = crate::numbers_file::table_now();
    // the longest beginning of the list that was cut out of this body before
    let known = MINE.with_borrow(|m| {
        let fits = |j: &&Many| j.how == how && j.with.0 == table && j.near == near && j.tools.len() <= tools.len() && *j.a == *a && j.tools.iter().zip(tools).all(|(x, y)| **x == *y);
        m.many.iter().filter(fits).max_by_key(|j| j.tools.len()).cloned()
    });
    if let Some(k) = known.as_ref().filter(|k| k.tools.len() == tools.len()) {
        joined_again(k.with.1);
        return k.clone();
    }
    let (from, start) = known.as_ref().map_or((0, a), |k| (k.tools.len(), &*k.made));
    let (mut left, mut idle) = known.as_ref().map_or_else(Default::default, |k| (k.left.clone(), k.idle.clone()));
    let had = known.as_ref().map_or_else(Gaps::default, |k| k.with.1);
    joined_again(had);
    let (made, gaps) = crate::combining::joining(|| if how != 'c' {
        match crate::combining::joined_at_once(start, &tools[from..], how) {
            Ok((b, l, i)) => {
                left.extend(l.iter().map(|k| from + k));
                idle.extend(i.iter().map(|k| from + k));
                b
            }
            Err(_) => {
                left.extend(from..tools.len());
                start.clone()
            }
        }
    } else { match crate::combining::at_once(start, &tools[from..]) {
        Ok(c) => {
            left.extend(c.left.iter().map(|l| from + l.0));
            // which tools have a face in it
            let mut first = 0u32;
            for (i, t) in tools[from..].iter().enumerate() {
                let own = first..first + t.faces.len() as u32;
                first = own.end;
                if !c.left.iter().any(|l| l.0 == i) && !c.change.faces.iter().any(|s| matches!(s, cadaster_kernel::Source::Tool(k) if own.contains(k))) {
                    idle.push(from + i);
                }
            }
            c.change.body
        }
        Err(_) => {
            left.extend(from..tools.len());
            start.clone()
        }
    } });
    MINE.with_borrow_mut(|m| {
        let (a, tools) = (m.share(a), tools.iter().map(|t| m.share(t)).collect());
        let many = Many { a, tools, near, how, made: m.share(&made), left, idle, with: (table, had.and(gaps)) };
        m.many.push_front(many.clone());
        m.many.truncate(KEPT_MANY);
        many
    })
}

// ---------------------------------------------------------------- from thread to thread, into a file and back

/// the answers of this thread; it has none after it
pub(crate) fn take() -> Answers {
    let mut all = MINE.with_borrow_mut(std::mem::take);
    all.edges = crate::fillet::take_answers();
    all
}

/// this thread has these answers too
pub(crate) fn give(all: Answers) {
    MINE.with_borrow_mut(|m| {
        // (the ones that come are the newest)
        let (joined, pulled, many) = (std::mem::replace(&mut m.joined, all.joined), std::mem::replace(&mut m.pulled, all.pulled), std::mem::replace(&mut m.many, all.many));
        m.joined.extend(joined);
        m.pulled.extend(pulled);
        m.many.extend(many);
        m.many.truncate(KEPT_MANY);
        m.joined.truncate(KEPT);
        m.pulled.truncate(KEPT);
    });
    crate::fillet::give_answers(all.edges);
}

/// everything is forgotten (another project is opened; tests)
pub(crate) fn forget() {
    let _ = take();
    COLD.with_borrow_mut(|c| *c = None);
}

/// answers that lie in these bytes (`put` wrote them): they are read when the first one is asked for
pub(crate) fn cold(bytes: Vec<u8>) {
    COLD.with_borrow_mut(|c| *c = Some(Arc::new(bytes)));
}

pub(crate) fn warm() {
    let Some(b) = COLD.with_borrow_mut(Option::take) else { return };
    // (what cannot be read is no loss: the work is done once more)
    if let Some(all) = crate::fullfile::split(&b).and_then(|p| read(&p)) {
        give(all);
    }
}

fn read(pieces: &[&[u8]]) -> Option<Answers> {
    let (first, blobs) = pieces.split_first()?;
    let r = &mut In::new(first, blobs.to_vec());
    let joined = Vec::<((Arc<Body>, Arc<Body>), ((char, bool, bool), [f64; 2]), (Arc<Body>, bool))>::take(r).ok()?;
    let pulled = Vec::<((Arc<Body>, Arc<Body>), bool, Arc<Body>)>::take(r).ok()?;
    let edges = crate::fillet::read_answers(r).ok()?;
    // (a file of a version before 0.0.89 has none)
    let many = Vec::<((Arc<Body>, Vec<Arc<Body>>), (bool, Arc<Body>), (Vec<usize>, Vec<usize>))>::take(r).unwrap_or_default();
    Some(Answers {
        joined: joined.into_iter().map(|((a, tool), (how, quality), made)| Joined { a, tool, how, quality, made: Ok(made), with: Default::default() }).collect(),
        pulled: pulled.into_iter().map(|((a, piece), cut, made)| Pulled { a, piece, cut, made: Ok(made), with: Default::default() }).collect(),
        many: many.into_iter().map(|((a, tools), (near, made), (left, idle))| Many { a, tools, near, how: 'c', made, left, idle, with: Default::default() }).collect(),
        edges,
    })
}

/// the answers of this thread as bytes for `cold`; what was refused is left out. Answers that were not even
/// read since the start go back as they came
pub(crate) fn put() -> Vec<u8> {
    if let Some(b) = COLD.with_borrow(Clone::clone) {
        return (*b).clone();
    }
    let mut w = Out::default();
    MINE.with_borrow(|m| {
        let joined: Vec<_> = m.joined.iter().filter(|j| j.with.0 == 0).filter_map(|j| Some(((j.a.clone(), j.tool.clone()), (j.how, j.quality), j.made.clone().ok()?))).collect();
        let pulled: Vec<_> = m.pulled.iter().filter(|j| j.with.0 == 0).filter_map(|j| Some(((j.a.clone(), j.piece.clone()), j.cut, j.made.clone().ok()?))).collect();
        joined.put(&mut w);
        pulled.put(&mut w);
    });
    crate::fillet::put_answers(&mut w);
    MINE.with_borrow(|m| {
        let many: Vec<_> = m.many.iter().filter(|j| j.how == 'c' && j.with.0 == 0).map(|j| ((j.a.clone(), j.tools.clone()), (j.near, j.made.clone()), (j.left.clone(), j.idle.clone()))).collect();
        many.put(&mut w);
    });
    let mut pieces = vec![w.bytes];
    pieces.append(&mut w.blobs);
    crate::fullfile::join(&pieces)
}

#[cfg(test)]
#[path = "once_tests.rs"]
mod tests;
