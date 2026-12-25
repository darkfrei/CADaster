// prism: an outline pulled from z = 0 to z = height, with through holes

use crate::bent;
use crate::geom::signed_area;
use crate::model::*;
use crate::outline::Outline;
use crate::refusal::Refusal;
use crate::validate::validate;

// loops a wall contributes to the top and bottom plane
struct Rim {
    top: Loop,
    bottom: Loop,
}

pub fn prism(outer: &Outline, holes: &[Outline], height: f64) -> Result<Body, Refusal> {
    if std::iter::once(outer).chain(holes).any(crate::curved::has_curve) {
        return crate::curved::pulled(outer, holes, height);
    }
    validate(outer, holes, height)?;
    let mut b = Body::empty();
    let top = b.push_face(plane_face([0.0, 0.0, height], [0.0, 0.0, 1.0]));
    let bot = b.push_face(plane_face([0.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
    let rim = add_wall(&mut b, outer, height, false);
    b.faces[top.0 as usize].outer = rim.top;
    b.faces[bot.0 as usize].outer = rim.bottom;
    for h in holes {
        let rim = add_wall(&mut b, h, height, true);
        b.faces[top.0 as usize].inner.push(rim.top);
        b.faces[bot.0 as usize].inner.push(rim.bottom);
    }
    b.caps.push((top, bot));
    Ok(b)
}

fn plane_face(origin: Vec3, normal: Vec3) -> Face {
    Face { surface: Surface::Plane { origin, normal }, outward: true, outer: Vec::new(), inner: Vec::new() }
}

fn add_wall(b: &mut Body, o: &Outline, h: f64, hole: bool) -> Rim {
    match o {
        Outline::Circle { center, radius } => {
            let (et, eb, _) = b.add_circle_wall(*center, *radius, 0.0, h, hole);
            // a hole is an inner loop of the planes, an outer wall an outer loop
            Rim { top: vec![(et, hole)], bottom: vec![(eb, !hole)] }
        }
        Outline::Path(p) => add_path_wall(b, p, h, hole),
        Outline::Bent { start, sides } => {
            let mut g = bent::segs(*start, sides);
            // outer outlines run counter-clockwise, holes clockwise, as paths do
            if (bent::area(&g) > 0.0) == hole {
                g = bent::reverse(&g);
            }
            let (top, bottom) = bent::add_walls(b, &g, (0.0, h), true);
            Rim { top, bottom }
        }
    }
}

// outer paths run counter-clockwise, hole paths clockwise, seen from above
fn add_path_wall(b: &mut Body, p: &[[f64; 2]], h: f64, hole: bool) -> Rim {
    let mut pts = p.to_vec();
    if (signed_area(&pts) > 0.0) == hole {
        pts.reverse();
    }
    let n = pts.len();
    let vb: Vec<VertexId> = pts.iter().map(|q| b.push_vertex([q[0], q[1], 0.0])).collect();
    let vt: Vec<VertexId> = pts.iter().map(|q| b.push_vertex([q[0], q[1], h])).collect();
    let line = |b: &mut Body, from: VertexId, to: VertexId| b.push_edge(Edge::Line { from, to });
    let eb: Vec<EdgeId> = (0..n).map(|i| line(b, vb[i], vb[(i + 1) % n])).collect();
    let et: Vec<EdgeId> = (0..n).map(|i| line(b, vt[i], vt[(i + 1) % n])).collect();
    let ev: Vec<EdgeId> = (0..n).map(|i| line(b, vb[i], vt[i])).collect();
    for i in 0..n {
        let j = (i + 1) % n;
        let (d, o) = ([pts[j][0] - pts[i][0], pts[j][1] - pts[i][1]], pts[i]);
        let len = (d[0] * d[0] + d[1] * d[1]).sqrt();
        let normal = [d[1] / len, -d[0] / len, 0.0];
        let mut f = plane_face([o[0], o[1], 0.0], normal);
        f.outer = vec![(eb[i], false), (ev[j], false), (et[i], true), (ev[i], true)];
        b.push_face(f);
    }
    Rim { top: et.iter().map(|&e| (e, false)).collect(), bottom: eb.iter().rev().map(|&e| (e, true)).collect() }
}
