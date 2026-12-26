// input checks for prism(): every refusal is decided before anything is built

use crate::geom::*;
use crate::bent;
use crate::outline::{Outline, Side};
use crate::refusal::Refusal;

pub fn validate(outer: &Outline, holes: &[Outline], height: f64) -> Result<(), Refusal> {
    let all = || std::iter::once(outer).chain(holes.iter());
    if !height.is_finite() || !all().all(finite) {
        return Err(Refusal::NotFinite);
    }
    if height <= 0.0 || !all().all(positive) {
        return Err(Refusal::NotPositive);
    }
    for o in all() {
        check_path(o)?;
    }
    for h in holes {
        if outer.gap(h) <= num!(length.contact.geom_tol) || !outer.contains(h.rep()) {
            return Err(Refusal::HoleOutside);
        }
    }
    check_holes_apart(holes)
}

pub(crate) fn finite(o: &Outline) -> bool {
    match o {
        Outline::Path(p) => p.iter().all(|q| q[0].is_finite() && q[1].is_finite()),
        Outline::Circle { center, radius } => center[0].is_finite() && center[1].is_finite() && radius.is_finite(),
        Outline::Bent { start, sides } => {
            let ok = |q: &[f64; 2]| q[0].is_finite() && q[1].is_finite();
            ok(start)
                && sides.iter().all(|s| match s {
                    Side::Line(t) => ok(t),
                    Side::Arc { to, center, .. } => ok(to) && ok(center),
                    Side::Curve(c) => c.ctrl().iter().all(ok) && c.w.iter().all(|w| w.is_finite()),
                })
        }
    }
}

pub(crate) fn positive(o: &Outline) -> bool {
    match o {
        Outline::Circle { radius, .. } => *radius > 0.0,
        Outline::Path(_) | Outline::Bent { .. } => true,
    }
}

pub(crate) fn check_path(o: &Outline) -> Result<(), Refusal> {
    let p = match o {
        Outline::Path(p) => p,
        Outline::Circle { .. } => return Ok(()),
        Outline::Bent { start, sides } => return bent::check(*start, sides),
    };
    let n = p.len();
    if n < 3 {
        return Err(Refusal::TooFewPoints);
    }
    if (0..n).any(|i| dist(p[i], p[(i + 1) % n]) <= num!(length.zero_edge.geom_tol)) {
        return Err(Refusal::ZeroLengthSide);
    }
    for i in 0..n {
        for j in i + 1..n {
            if segments_clash(p, i, j) {
                return Err(Refusal::SelfCrossing);
            }
        }
    }
    if signed_area(p).abs() <= num!(area.zero.geom_tol) * num!(area.zero.geom_tol) {
        return Err(Refusal::SelfCrossing);
    }
    Ok(())
}

// sides i and j of a closed path touch or cross each other beyond their shared corner
fn segments_clash(p: &[[f64; 2]], i: usize, j: usize) -> bool {
    let n = p.len();
    let (a, b) = (p[i], p[(i + 1) % n]);
    let (c, d) = (p[j], p[(j + 1) % n]);
    if j == i + 1 {
        return seg_point_dist(a, b, d) <= num!(length.contact.geom_tol) || seg_point_dist(c, d, a) <= num!(length.contact.geom_tol);
    }
    if i == 0 && j == n - 1 {
        return seg_point_dist(a, b, c) <= num!(length.contact.geom_tol) || seg_point_dist(c, d, b) <= num!(length.contact.geom_tol);
    }
    seg_seg_dist(a, b, c, d) <= num!(length.contact.geom_tol)
}

fn conflict(a: &Outline, b: &Outline) -> bool {
    a.gap(b) <= num!(length.contact.geom_tol) || a.contains(b.rep()) || b.contains(a.rep())
}

fn overlap(a: &[f64; 4], b: &[f64; 4]) -> bool {
    a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3]
}

// uniform grid over the hole boxes, each pair of boxes is tested once
fn check_holes_apart(holes: &[Outline]) -> Result<(), Refusal> {
    let n = holes.len();
    if n < 2 {
        return Ok(());
    }
    let boxes: Vec<[f64; 4]> = holes
        .iter()
        .map(|h| {
            let b = h.bbox();
            [b[0] - num!(length.margin.geom_tol), b[1] - num!(length.margin.geom_tol), b[2] + num!(length.margin.geom_tol), b[3] + num!(length.margin.geom_tol)]
        })
        .collect();
    let grid = Grid::new(&boxes);
    for cell in 0..grid.cells() {
        let items = grid.items(cell);
        for (k, &i) in items.iter().enumerate() {
            for &j in &items[k + 1..] {
                let (i, j) = (i as usize, j as usize);
                if !overlap(&boxes[i], &boxes[j]) || grid.first_common_cell(&boxes[i], &boxes[j]) != cell {
                    continue;
                }
                if conflict(&holes[i], &holes[j]) {
                    return Err(Refusal::HolesTouch);
                }
            }
        }
    }
    Ok(())
}

struct Grid {
    min: [f64; 2],
    cell: f64,
    nx: usize,
    ny: usize,
    start: Vec<u32>,
    list: Vec<u32>,
}

impl Grid {
    fn new(boxes: &[[f64; 4]]) -> Grid {
        let n = boxes.len();
        let mut lo = [f64::MAX; 2];
        let mut hi = [f64::MIN; 2];
        let mut ext = 0.0;
        for b in boxes {
            lo = [lo[0].min(b[0]), lo[1].min(b[1])];
            hi = [hi[0].max(b[2]), hi[1].max(b[3])];
            ext += (b[2] - b[0]).max(b[3] - b[1]);
        }
        let (w, h) = ((hi[0] - lo[0]).max(num!(length.smallest_size.solids)), (hi[1] - lo[1]).max(num!(length.smallest_size.solids)));
        let cell = (2.0 * ext / n as f64).max((w * h / (4.0 * n as f64 + 16.0)).sqrt()).max(num!(length.smallest_size.solids));
        let nx = ((w / cell) as usize + 1).min(1 << int!(samples.grid.solids_new, i32));
        let ny = ((h / cell) as usize + 1).min(1 << int!(samples.grid.solids_new, i32));
        let mut g = Grid { min: lo, cell, nx, ny, start: vec![0; nx * ny + 1], list: Vec::new() };
        g.fill(boxes);
        g
    }

    fn range(&self, b: &[f64; 4]) -> (usize, usize, usize, usize) {
        let (x0, y0) = self.at(b[0], b[1]);
        let (x1, y1) = self.at(b[2], b[3]);
        (x0, y0, x1, y1)
    }

    fn at(&self, x: f64, y: f64) -> (usize, usize) {
        let cx = (((x - self.min[0]) / self.cell).floor().max(0.0) as usize).min(self.nx - 1);
        let cy = (((y - self.min[1]) / self.cell).floor().max(0.0) as usize).min(self.ny - 1);
        (cx, cy)
    }

    fn fill(&mut self, boxes: &[[f64; 4]]) {
        for b in boxes {
            let (x0, y0, x1, y1) = self.range(b);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    self.start[y * self.nx + x + 1] += 1;
                }
            }
        }
        for c in 0..self.nx * self.ny {
            self.start[c + 1] += self.start[c];
        }
        let mut pos = self.start.clone();
        self.list = vec![0; self.start[self.nx * self.ny] as usize];
        for (i, b) in boxes.iter().enumerate() {
            let (x0, y0, x1, y1) = self.range(b);
            for y in y0..=y1 {
                for x in x0..=x1 {
                    let c = y * self.nx + x;
                    self.list[pos[c] as usize] = i as u32;
                    pos[c] += 1;
                }
            }
        }
    }

    fn cells(&self) -> usize {
        self.nx * self.ny
    }

    fn items(&self, c: usize) -> &[u32] {
        &self.list[self.start[c] as usize..self.start[c + 1] as usize]
    }

    fn first_common_cell(&self, a: &[f64; 4], b: &[f64; 4]) -> usize {
        let (x, y) = self.at(a[0].max(b[0]), a[1].max(b[1]));
        y * self.nx + x
    }
}
