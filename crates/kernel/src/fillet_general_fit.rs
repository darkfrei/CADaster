// the general fillet as splines (docs/research-fillet-general.md, 3 and 4): interpolation by
// splines of degree ALONG, the canal surface of a path as one rational surface, and its true error.

use crate::boolean_pool::{len3, unit3};
use crate::fillet_general_path::{Cut, Path};
use crate::geom::{cross3, dot3, sub3};
use crate::model::Vec3;
use crate::refusal::{trace, Refusal};
use crate::spline::SplineCurve;
use crate::spline_surface::{Patch, SplineSurface};

/// degree along the path
#[allow(dead_code)] pub(crate) const ALONG: usize = crate::numbers::DEFAULT.samples.along.fillet_along as usize;
/// most pieces along the path
#[allow(dead_code)] const MOST: usize = crate::numbers::DEFAULT.samples.along.fillet_most as usize;

/// clamped knots with simple inner ones at the breaks, as one list
fn flat(breaks: &[f64], p: usize) -> Vec<f64> {
    let n = breaks.len();
    let mut out = vec![breaks[0]; p];
    out.extend_from_slice(breaks);
    out.extend(std::iter::repeat(breaks[n - 1]).take(p));
    out
}

/// the places at which a spline with these breaks is interpolated: one for each control point (the mean of
/// its p inner knots), so the equations always have one solution
pub(crate) fn sites(breaks: &[f64], p: usize) -> Vec<f64> {
    let u = flat(breaks, p);
    let n = u.len() - p - 1;
    (0..n).map(|i| if i == 0 { u[0] } else if i == n - 1 { u[n] } else { u[i + 1..=i + p].iter().sum::<f64>() / p as f64 }).collect()
}

/// control values of the spline of degree p that takes the rows of `values` at `sites(breaks, p)`
pub(crate) fn interpolate(breaks: &[f64], p: usize, values: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    let u = flat(breaks, p);
    let at = sites(breaks, p);
    let n = at.len();
    if values.len() != n {
        return None;
    }
    // the band: row i holds the columns i - p ..= i + p
    let wide = 2 * p + 1;
    let mut m = vec![0.0; n * wide];
    for (i, &t) in at.iter().enumerate() {
        let k = (u[p..=n].partition_point(|x| *x <= t) + p - 1).min(n - 1);
        let mut b = vec![0.0; p + 1];
        b[0] = 1.0;
        for d in 1..=p {
            let mut saved = 0.0;
            for r in 0..d {
                let (hi, lo) = (u[k + r + 1], u[k + 1 + r - d]);
                let q = b[r] / (hi - lo);
                b[r] = saved + (hi - t) * q;
                saved = (t - lo) * q;
            }
            b[d] = saved;
        }
        for (r, x) in b.iter().enumerate() {
            let j = k - p + r;
            if *x != 0.0 {
                m[i * wide + (j + p).checked_sub(i).filter(|c| *c < wide)?] = *x;
            }
        }
    }
    // elimination without exchange of rows: the matrix is totally positive
    let mut x = values.to_vec();
    for i in 0..n {
        let d = m[i * wide + p];
        if !(d.abs() > num!(relative.degenerate.round)) {
            return None;
        }
        for r in i + 1..(i + p + 1).min(n) {
            let f = m[r * wide + i + p - r] / d;
            if f == 0.0 {
                continue;
            }
            for j in i..(i + p + 1).min(n) {
                m[r * wide + j + p - r] -= f * m[i * wide + j + p - i];
            }
            let (a, b) = x.split_at_mut(r);
            b[0].iter_mut().zip(&a[i]).for_each(|(y, z)| *y -= f * z);
        }
    }
    for i in (0..n).rev() {
        let (a, b) = x.split_at_mut(i + 1);
        for j in i + 1..(i + p + 1).min(n) {
            let f = m[i * wide + j + p - i];
            a[i].iter_mut().zip(&b[j - i - 1]).for_each(|(y, z)| *y -= f * z);
        }
        let d = m[i * wide + p];
        a[i].iter_mut().for_each(|y| *y /= d);
    }
    Some(x)
}

/// multiplicities of the breaks
fn mults(n: usize, p: usize) -> Vec<usize> {
    let mut m = vec![1; n];
    (m[0], m[n - 1]) = (p + 1, p + 1);
    m
}

/// a plain spline curve through points at `sites(breaks, ALONG)`
pub(crate) fn curve(breaks: &[f64], points: &[Vec3], closed: bool) -> Option<SplineCurve> {
    let rows: Vec<Vec<f64>> = points.iter().map(|p| p.to_vec()).collect();
    let c = interpolate(breaks, int!(samples.along.fillet_along, usize), &rows)?;
    let c = SplineCurve { degree: int!(samples.along.fillet_along, usize), points: c.iter().map(|r| [r[0], r[1], r[2]]).collect(), weights: None, knots: breaks.to_vec(), mults: mults(breaks.len(), int!(samples.along.fillet_along, usize)), closed };
    c.fault().is_none().then_some(c)
}

/// a fitted fillet surface: u from the first face to the second, v the length along the path
#[derive(Debug)]
pub(crate) struct Canal {
    pub surface: SplineSurface,
    /// the touch curves: the borders u = 0 and u = 1 of the surface
    pub touch: [SplineCurve; 2],
    /// largest distance (mm) of the surface from the true one, also of the touch curves from the
    /// true ones
    pub error: f64,
    /// largest angle (radians) between the fillet and a face along their touch curve
    pub kink: f64,
}

// the numbers that are fitted: the feet, and the corner points of `halves` equal arcs between them
fn row(cut: &Cut, r: f64, halves: usize) -> Vec<f64> {
    let mut v = cut.p[0].to_vec();
    let mut corner = |a: Vec3, b: Vec3| {
        let c = dot3(a, b);
        // cosine of half the angle
        let w = ((1.0 + c) / 2.0).sqrt();
        v.extend((0..3).map(|i| w * (cut.c[i] + r * (a[i] + b[i]) / (1.0 + c))));
        v.push(w);
    };
    if halves == 1 {
        corner(cut.a[0], cut.a[1]);
    } else {
        let s: Vec3 = std::array::from_fn(|i| cut.a[0][i] + cut.a[1][i]);
        let m = s.map(|x| x / len3(s));
        corner(cut.a[0], m);
        corner(m, cut.a[1]);
        v.extend((0..3).map(|i| cut.c[i] + r * m[i]));
    }
    v.extend(cut.p[1]);
    v
}

fn build(breaks: &[f64], rows: &[Vec<f64>], halves: usize, closed: bool) -> Option<(SplineSurface, [SplineCurve; 2])> {
    let c = interpolate(breaks, int!(samples.along.fillet_along, usize), rows)?;
    let n = c.len();
    let m = c[0].len();
    let plain = |k: usize| -> Vec<(Vec3, f64)> { c.iter().map(|r| ([r[k], r[k + 1], r[k + 2]], 1.0)).collect() };
    let weighed = |k: usize| -> Vec<(Vec3, f64)> { c.iter().map(|r| ([r[k] / r[k + 3], r[k + 1] / r[k + 3], r[k + 2] / r[k + 3]], r[k + 3])).collect() };
    let net = if halves == 1 { vec![plain(0), weighed(3), plain(m - 3)] } else { vec![plain(0), weighed(3), plain(11), weighed(7), plain(m - 3)] };
    let border = |k: usize| SplineCurve {
        degree: int!(samples.along.fillet_along, usize),
        points: net[k].iter().map(|x| x.0).collect(),
        weights: None,
        knots: breaks.to_vec(),
        mults: mults(breaks.len(), int!(samples.along.fillet_along, usize)),
        closed,
    };
    let touch = [border(0), border(net.len() - 1)];
    let s = SplineSurface {
        degree: [2, int!(samples.along.fillet_along, usize)],
        nv: n,
        points: net.iter().flatten().map(|x| x.0).collect(),
        weights: Some(net.iter().flatten().map(|x| x.1).collect()),
        knots: [(0..=halves).map(|k| k as f64 / halves as f64).collect(), breaks.to_vec()],
        mults: [if halves == 1 { vec![3, 3] } else { vec![3, 2, 3] }, mults(breaks.len(), int!(samples.along.fillet_along, usize))],
        closed: [false, closed],
    };
    s.fault().is_none().then_some((s, touch))
}

/// how far the surface is from the true one at the length v: distance, and the angle to the faces
fn miss(path: &Path, patch: &Patch, v: f64) -> Result<(f64, f64), Refusal> {
    let (mut far, mut kink) = (0.0f64, 0.0f64);
    let r = path.pair.r;
    for u in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let j = patch.first([u, v]);
        let cut = path.beside(j.p, v)?;
        far = far.max((len3(sub3(j.p, cut.c)) - r).abs());
        if u == 0.0 || u == 1.0 {
            let k = u as usize;
            far = far.max(len3(sub3(j.p, cut.p[k])));
            let n = unit3(j.cross()).ok_or_else(|| trace(Refusal::FilletTolerance, file!(), line!()))?;
            kink = kink.max(len3(cross3(n, cut.a[k])).min(1.0).asin());
        }
    }
    Ok((far, kink))
}

/// the fillet surface of a path within `tolerance` (mm)
pub(crate) fn canal(path: &Path, tolerance: f64) -> Result<Canal, Refusal> {
    let l = path.length();
    let no = || trace(Refusal::FilletTolerance, file!(), line!());
    // the arcs: one piece up to 100 degrees
    let mut widest = 1.0f64;
    let mut turn = 0.0;
    let mut last: Option<Cut> = None;
    for n in &path.nodes {
        let c = path.at(n.s)?;
        widest = widest.min(c.cos());
        if let Some(b) = last {
            turn += [(b.t, c.t), (b.a[0], c.a[0]), (b.a[1], c.a[1])].iter().map(|(x, y)| len3(cross3(*x, *y))).fold(0.0, f64::max);
        }
        last = Some(c);
    }
    let halves = if widest < -num!(angle.limit.fillet_canal) { 2 } else { 1 };
    // pieces of about 0.6 radians to start with
    let n = ((turn / num!(angle.limit.fillet_canal_2)).ceil() as usize).clamp(2, int!(samples.along.fillet_most, usize) / 2);
    let mut breaks: Vec<f64> = (0..=n).map(|k| l * k as f64 / n as f64).collect();
    loop {
        let rows: Vec<Vec<f64>> = sites(&breaks, int!(samples.along.fillet_along, usize)).iter().map(|s| path.at(*s).map(|c| row(&c, path.pair.r, halves))).collect::<Result<_, _>>()?;
        let (surface, touch) = build(&breaks, &rows, halves, path.closed).ok_or_else(no)?;
        let patch = Patch::new(&surface);
        let (mut error, mut kink) = (0.0f64, 0.0f64);
        let mut finer = vec![breaks[0]];
        for w in breaks.windows(2) {
            let mut bad = 0.0f64;
            for k in [0.1, 0.3, 0.5, 0.7, 0.9] {
                let (d, a) = miss(path, &patch, w[0] + k * (w[1] - w[0]))?;
                bad = bad.max(d);
                kink = kink.max(a);
            }
            error = error.max(bad);
            // (well over the tolerance: a halved piece of degree 5 is 64 times better)
            if bad > tolerance {
                let parts = if bad > num!(relative.factor_on_tolerance.fillet_canal) * tolerance { 3 } else { 2 };
                finer.extend((1..parts).map(|i| w[0] + (w[1] - w[0]) * i as f64 / parts as f64));
            }
            finer.push(w[1]);
        }
        if error <= tolerance {
            return Ok(Canal { surface, touch, error, kink });
        }
        if finer.len() > int!(samples.along.fillet_most, usize) {
            return Err(no());
        }
        breaks = finer;
    }
}
