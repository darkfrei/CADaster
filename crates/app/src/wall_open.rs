// A CUT THAT OPENS THE WALL OF A VASE (0.0.91): it is allowed, but not done in vases, so the answer says it. Found by the shape
// of the body: every way through a wall is one more handle of the solid (V - E + F of its closed mesh falls by 2). A blind cut,
// however deep, adds none. A solid vase has no wall and is left alone.
use crate::model::Part;
use crate::project::{Kind, Project};
use std::collections::HashMap;

/// the number of handles of a closed mesh; None: it is not closed
fn handles(points: &[[f64; 3]], triangles: &[[u32; 3]]) -> Option<i64> {
    let mut known: HashMap<[i64; 3], u32> = HashMap::new();
    let same: Vec<u32> = points.iter().map(|p| {
        let next = known.len() as u32;
        *known.entry(p.map(|x| (x * num!(output.rounding.model_handles)).round() as i64)).or_insert(next)
    }).collect();
    let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
    let mut used: std::collections::HashSet<u32> = Default::default();
    // (which points hang together: the bodies)
    let mut to: Vec<u32> = (0..known.len() as u32).collect();
    fn root(to: &mut [u32], mut i: u32) -> u32 {
        while to[i as usize] != i {
            to[i as usize] = to[to[i as usize] as usize];
            i = to[i as usize];
        }
        i
    }
    let mut faces = 0i64;
    for t in triangles {
        let t = t.map(|i| same[i as usize]);
        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
            continue;
        }
        faces += 1;
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            used.insert(a);
            *edges.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            let (x, y) = (root(&mut to, a), root(&mut to, b));
            to[x as usize] = y;
        }
    }
    if edges.values().any(|&n| n != 2) {
        return None;
    }
    let bodies = used.iter().map(|&i| root(&mut to, i)).collect::<std::collections::HashSet<_>>().len() as i64;
    Some(bodies - (used.len() as i64 - edges.len() as i64 + faces) / 2)
}

fn of(p: &Part) -> Option<i64> {
    handles(&p.points, &p.triangles)
}

/// the vases with a wall, and how many ways through it each has beyond those it was made with
pub(crate) fn openings(project: &Project) -> Vec<(String, i64)> {
    project.nodes.iter().filter_map(|n| {
        let Kind::Part(d) = &n.kind else { return None };
        d.vase.as_ref().filter(|k| k.wall > 0.0)?;
        let now = of(d.part.as_ref()?)?;
        let made = d.read.as_ref()?.part.body.mesh(num!(mesh.chord.model_openings));
        let alone = handles(&made.points, &made.triangles)?;
        Some((n.name.clone(), now - alone))
    }).collect()
}

/// what is added to the answer of a command after which a vase has more ways through its wall than before
pub(crate) fn warning(before: &[(String, i64)], project: &Project) -> String {
    openings(project).into_iter()
        .filter(|(name, n)| *n > before.iter().find(|b| &b.0 == name).map_or(0, |b| b.1).max(0))
        .map(|(name, _)| format!("   ! the wall of {name} is open here: the vase mode of a slicer breaks"))
        .collect()
}
