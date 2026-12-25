// THE CUT FACE of a section: a body is a mesh of its surface, so cutting it leaves an open shell.
// This makes the face that closes it, from the lines in which the plane cuts the triangles.
//
// The region is filled strip by strip, not joined to loops first: between two neighbouring heights
// of line ends no line starts or stops, so the lines that pass there, sorted and taken in pairs
// (even-odd), bound the material. A hole or a body in a body needs nothing extra.
use crate::app::App;
use crate::model::Part;

type P2 = [f64; 2];
type P3 = [f64; 3];

/// heights nearer than this are one (mm)
#[allow(dead_code)] const SAME: f64 = cadaster_kernel::numbers::DEFAULT.length.same_point.model_same;

/// the filled region inside these lines as four-sided pieces with two level sides: low left, low
/// right, high right, high left. A strip with an odd count of lines (the mesh is open there) is
/// left out: a wrong pair would fill the outside
fn strips(lines: &[[P2; 2]]) -> Vec<[P2; 4]> {
    // every line from its lower to its upper end; a level one bounds nothing
    let mut up: Vec<[P2; 2]> = lines.iter().map(|l| if l[0][1] <= l[1][1] { *l } else { [l[1], l[0]] }).filter(|l| l[1][1] - l[0][1] > num!(length.same_point.model_same)).collect();
    up.sort_by(|a, b| a[0][1].total_cmp(&b[0][1]));
    let mut heights: Vec<f64> = up.iter().flatten().map(|p| p[1]).collect();
    heights.sort_by(f64::total_cmp);
    heights.dedup_by(|a, b| *a - *b < num!(length.same_point.model_same));
    let (mut out, mut passing, mut next) = (vec![], Vec::<[P2; 2]>::new(), 0);
    for h in heights.windows(2) {
        let mid = (h[0] + h[1]) / 2.0;
        while next < up.len() && up[next][0][1] < mid {
            passing.push(up[next]);
            next += 1;
        }
        passing.retain(|l| l[1][1] > mid);
        let mut at: Vec<[f64; 3]> = passing
            .iter()
            .map(|l| {
                let x = |y: f64| l[0][0] + (l[1][0] - l[0][0]) * ((y - l[0][1]) / (l[1][1] - l[0][1])).clamp(0.0, 1.0);
                [x(mid), x(h[0]), x(h[1])]
            })
            .collect();
        if at.len() % 2 == 1 {
            continue;
        }
        at.sort_by(|a, b| a[0].total_cmp(&b[0]));
        for s in at.chunks_exact(2).filter(|s| s[1][0] - s[0][0] > num!(length.same_point.model_same)) {
            out.push([[s[0][1], h[0]], [s[1][1], h[0]], [s[1][2], h[1]], [s[0][2], h[1]]]);
        }
    }
    out
}

/// the cut face as triangles in space. `lines` lie in the plane with the normal n; every strip is
/// made `grow` mm higher on both sides, so that the card leaves no gap where two of them meet
pub(crate) fn fill(lines: &[[P3; 2]], n: P3, grow: f64) -> Vec<[P3; 3]> {
    let Some(first) = lines.first() else { return vec![] };
    let o = first[0];
    let cross = |a: P3, b: P3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = |a: P3, b: P3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    // any two directions in the plane
    let k = (0..3).min_by(|a, b| n[*a].abs().total_cmp(&n[*b].abs())).unwrap_or(0);
    let mut seed = [0.0; 3];
    seed[k] = 1.0;
    let u = cross(n, seed);
    let l = dot(u, u).sqrt().max(num!(guard.division.window));
    let u = u.map(|x| x / l);
    let v = cross(n, u);
    let flat: Vec<[P2; 2]> = lines.iter().map(|s| s.map(|p| [0, 1, 2].map(|i| p[i] - o[i])).map(|d| [dot(d, u), dot(d, v)])).collect();
    let space = |p: P2| [0, 1, 2].map(|i| o[i] + u[i] * p[0] + v[i] * p[1]);
    let mut out = vec![];
    for q in strips(&flat) {
        let [a, b, c, d] = [(q[0], -grow), (q[1], -grow), (q[2], grow), (q[3], grow)].map(|(p, g)| space([p[0], p[1] + g]));
        out.push([a, b, c]);
        out.push([a, c, d]);
    }
    out
}

/// a body cut open by a plane, for the picture
pub(crate) struct Open {
    /// what is left of its surface and its edges
    pub shell: Part,
    /// the lines in which the plane cuts it
    pub lines: Vec<[P3; 2]>,
    /// what bounds the cut face: these lines, and the faces that only lie on the plane
    pub rim: Vec<[P3; 2]>,
}

impl App {
    /// the plane of the section hides what lies behind the cut face: a ray that meets this part
    /// first from the inside went in through the cut face. The depth of the plane there, when so
    pub(crate) fn cap_depth(&self, sx: f64, sy: f64) -> Option<f64> {
        if !self.section {
            return None;
        }
        let (o, n) = self.section_plane();
        let a = self.view.at(&o, self.size.0, self.size.1);
        let m = self.view.turn.map(|r| r[0] * n[0] + r[1] * n[1] + r[2] * n[2]);
        (m[2].abs() > num!(angle.parallel.model)).then(|| a[2] - ((sx - a[0]) * m[0] + (a[1] - sy) * m[1]) / m[2])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(p: &[P2]) -> Vec<[P2; 2]> {
        (0..p.len()).map(|i| [p[i], p[(i + 1) % p.len()]]).collect()
    }

    fn area(q: &[[P2; 4]]) -> f64 {
        q.iter().map(|q| ((q[1][0] - q[0][0]) + (q[2][0] - q[3][0])) / 2.0 * (q[2][1] - q[0][1])).sum()
    }

    #[test]
    fn holes_and_bodies_in_holes_are_even_odd() {
        let mut l = ring(&[[0.0, 0.0], [10.0, 0.0], [12.0, 10.0], [0.0, 10.0]]);
        assert!((area(&strips(&l)) - 110.0).abs() < 1e-9);
        l.extend(ring(&[[2.0, 2.0], [2.0, 8.0], [8.0, 8.0], [8.0, 2.0]]));
        assert!((area(&strips(&l)) - 74.0).abs() < 1e-9);
        l.extend(ring(&[[4.0, 4.0], [6.0, 4.0], [5.0, 6.0]]));
        assert!((area(&strips(&l)) - 76.0).abs() < 1e-9);
        // the same region twice is nothing: how a face that only lies on the plane is taken out
        let twice = [ring(&[[0.0, 0.0], [3.0, 1.0], [1.0, 4.0]]), ring(&[[0.0, 0.0], [3.0, 1.0], [1.0, 4.0]])].concat();
        assert!(area(&strips(&twice)).abs() < 1e-9);
    }

    #[test]
    fn an_open_outline_fills_nothing_outside() {
        let mut l = ring(&[[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]]);
        l.push([[-20.0, 4.0], [-20.0, 5.0]]);
        assert!((area(&strips(&l)) - 90.0).abs() < 1e-9);
    }

    #[test]
    fn a_tilted_plane_gives_triangles_in_it() {
        let n = [0.6, 0.0, 0.8];
        let at = |a: f64, b: f64| [1.0 + 0.8 * a, 2.0 + b, 3.0 - 0.6 * a];
        let p = [at(0.0, 0.0), at(5.0, 0.0), at(5.0, 4.0), at(0.0, 4.0)];
        let lines: Vec<[P3; 2]> = (0..4).map(|i| [p[i], p[(i + 1) % 4]]).collect();
        let t = fill(&lines, n, 0.0);
        let mut sum = 0.0;
        for [a, b, c] in &t {
            for q in [a, b, c] {
                assert!(((q[0] - 1.0) * n[0] + (q[1] - 2.0) * n[1] + (q[2] - 3.0) * n[2]).abs() < 1e-9);
            }
            let (d, e) = ([0, 1, 2].map(|i| b[i] - a[i]), [0, 1, 2].map(|i| c[i] - a[i]));
            let x = [d[1] * e[2] - d[2] * e[1], d[2] * e[0] - d[0] * e[2], d[0] * e[1] - d[1] * e[0]];
            sum += (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt() / 2.0;
        }
        assert!((sum - 20.0).abs() < 1e-9, "{sum}");
    }
}
