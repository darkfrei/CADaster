// deleting faces, what to select instead (defeature.rs): when faces cannot go alone, the things they belong to are tried - the hollow they are a part of,
// what stands out with them, the chain of smooth faces - and the first one that can be deleted is named. Nothing is named that was not tried.

use super::*;

/// a thing of more faces is not proposed
#[allow(dead_code)] const MOST: usize = crate::numbers::DEFAULT.steps.retries.defeature_most as usize;

/// the faces reached from the chosen ones over edges that `over` lets pass (outer Some(true), inner Some(false), smooth None)
fn spread(at: &Around, from: &[usize], over: &dyn Fn(Option<bool>) -> bool) -> Vec<usize> {
    let mut out: BTreeSet<usize> = from.iter().copied().collect();
    let mut open = from.to_vec();
    while let Some(f) = open.pop() {
        for &(e, back) in loops_of(&at.body.faces[f]).flatten() {
            let Some(g) = at.uses[e.0 as usize][usize::from(!back)].map(|g| g.0 as usize) else { continue };
            if out.len() <= int!(steps.retries.defeature_most, usize) && !out.contains(&g) && over(edge_convex(at, e)) {
                out.insert(g);
                open.push(g);
            }
        }
    }
    out.into_iter().collect()
}

fn list(l: &[usize]) -> String {
    let run = l.windows(2).all(|w| w[1] == w[0] + 1);
    if run && l.len() > 2 {
        return format!("faces {} to {}", l[0], l[l.len() - 1]);
    }
    let l: Vec<String> = l.iter().map(|x| x.to_string()).collect();
    format!("faces {} and {}", l[..l.len() - 1].join(", "), l[l.len() - 1])
}

/// a strip: far longer than wide
fn narrow(b: &Body, f: usize) -> bool {
    let area = b.face_terms_checked(&b.faces[f]).map_or(0.0, |t| t.1);
    let round: f64 = loops_of(&b.faces[f]).flatten().filter_map(|u| b.edge_curve(u.0)).map(|c| c.samples(16).windows(2).map(|w| len3(sub3(w[1], w[0]))).sum::<f64>()).sum();
    area < num!(mesh.heuristic.defeature_narrow) * (0.5 * round).powi(2)
}

/// the words behind a refusal: what can be deleted that these faces belong to, or that nothing of the kind can
pub(super) fn instead(b: &Body, gone: &[usize]) -> String {
    let at = Around::new(b);
    // the end of one round wall: nothing else is there that it could meet
    let beside: BTreeSet<usize> = gone.iter().flat_map(|f| loops_of(&b.faces[*f]).flatten()).flat_map(|u| at.uses[u.0 .0 as usize]).flatten().map(|f| f.0 as usize).filter(|f| !gone.contains(f)).collect();
    if let [f] = beside.into_iter().collect::<Vec<_>>()[..] {
        if gone.len() == 1 && matches!(b.faces[f].surface, Surface::Cylinder { .. } | Surface::Cone { .. }) {
            return format!(". {} would go on there without an end, so this end has to stay; it can be moved (Move)", words(b, f));
        }
    }
    // (a narrow ledge belongs to nothing smaller than the body)
    let none = || String::from(". No hollow, boss or chain that it belongs to can be deleted as a whole either");
    if gone.iter().all(|f| ledge::is_ledge(&at, *f) && narrow(b, *f)) {
        return none();
    }
    let mut large = false;
    let mut tried: Vec<Vec<usize>> = vec![gone.to_vec()];
    let ways: [&dyn Fn(Option<bool>) -> bool; 3] = [&|x| x.is_none(), &|x| x != Some(true), &|x| x != Some(false)];
    for over in ways {
        let set = spread(&at, gone, over);
        // (that much is not tried, and not said to be impossible)
        large |= set.len() > int!(steps.retries.defeature_most, usize) && 2 * set.len() <= b.faces.len() + 2;
        if set.len() > int!(steps.retries.defeature_most, usize) || 2 * set.len() > b.faces.len() + 2 || tried.contains(&set) {
            continue;
        }
        if one_group_first(b, &set, false).is_ok_and(|c| c.with.is_empty() && guard::measured(&at, &set, &c.swallowed, &c.change, c.volume).is_ok()) {
            return format!(". What can be deleted: {} together ({})", list(&set), crate::defeature_words::gone(&at, &set));
        }
        tried.push(set);
    }
    if large { format!(". It belongs to something of more than {} faces; whether that can be deleted as a whole was not tried", int!(steps.retries.defeature_most, usize)) } else { none() }
}
