//! A net of triangles as other programs write it (STL): read, looked at, cut by a plane. It is no body: nothing here makes one of it.
//! What is computed is exact for the triangles; how near they are to what they were made of is not known here.
use crate::model::Vec3;
use std::collections::HashMap;

/// triangles over common points; the corners run counter-clockwise seen from outside
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Net {
    pub points: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
    /// triangles of the file without a size (two corners in one place), left out
    pub empty: usize,
}

/// a line in which a plane cuts a net, in the coordinates of the plane. Its last point is not the first one again when it is closed
#[derive(Clone, Debug, PartialEq)]
pub struct NetLine {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Net {
    /// triangles given corner by corner: corners with the same numbers become one point
    pub fn welded(corners: impl Iterator<Item = [Vec3; 3]>) -> Net {
        let mut at: HashMap<[u64; 3], u32> = HashMap::new();
        let mut n = Net::default();
        for t in corners {
            let k = t.map(|p| {
                // (0 and -0 are one place)
                let p = p.map(|v| v + 0.0);
                *at.entry(p.map(f64::to_bits)).or_insert_with(|| {
                    n.points.push(p);
                    n.points.len() as u32 - 1
                })
            });
            if k[0] == k[1] || k[1] == k[2] || k[2] == k[0] {
                n.empty += 1;
            } else {
                n.triangles.push(k);
            }
        }
        n
    }

    pub fn corners(&self, t: usize) -> [Vec3; 3] {
        self.triangles[t].map(|k| self.points[k as usize])
    }

    /// the smallest and the largest corner of the box round all points that a triangle uses
    pub fn bounds(&self) -> Option<[Vec3; 2]> {
        let mut b = [[f64::MAX; 3], [f64::MIN; 3]];
        for p in self.triangles.iter().flatten().map(|k| self.points[*k as usize]) {
            (0..3).for_each(|k| (b[0][k], b[1][k]) = (b[0][k].min(p[k]), b[1][k].max(p[k])));
        }
        (!self.triangles.is_empty()).then_some(b)
    }

    pub fn area(&self) -> f64 {
        (0..self.triangles.len()).map(|t| self.corners(t)).map(|[a, b, c]| { let n = cross(sub(b, a), sub(c, a)); dot(n, n).sqrt() / 2.0 }).sum()
    }

    /// the volume the triangles go round; it means something only for a closed net (`open_sides` 0)
    pub fn volume(&self) -> f64 {
        let o = self.points.first().copied().unwrap_or([0.0; 3]);
        (0..self.triangles.len()).map(|t| self.corners(t).map(|p| sub(p, o))).map(|[a, b, c]| dot(a, cross(b, c)) / 6.0).sum()
    }

    /// sides of triangles that have no partner running the other way: 0 for a closed net
    pub fn open_sides(&self) -> usize {
        let mut count: HashMap<(u32, u32), i32> = HashMap::with_capacity(self.triangles.len() * 3 / 2);
        for t in &self.triangles {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *count.entry((a.min(b), a.max(b))).or_insert(0) += if a < b { 1 } else { -1 };
            }
        }
        count.values().map(|c| c.unsigned_abs() as usize).sum()
    }

    /// the same net somewhere else: `rows` are the images of X, Y, Z
    pub fn placed(&self, shift: Vec3, [x, y, z]: [Vec3; 3]) -> Net {
        let put = |p: &Vec3| [0, 1, 2].map(|k| p[0] * x[k] + p[1] * y[k] + p[2] * z[k] + shift[k]);
        Net { points: self.points.iter().map(put).collect(), ..self.clone() }
    }

    /// The lines in which the plane through `o` with the directions `x` and `y` (unit, square to each other) cuts the net. A point that
    /// lies in the plane counts as above it (`x` cross `y` points up): the lines are those just below the plane, so nothing special
    /// happens where the plane goes through points and sides, and a face that lies in the plane gives its border once. With `below`
    /// such points count as below it: the lines just above. Closed lines run counter-clockwise round the material
    pub fn section(&self, o: Vec3, x: Vec3, y: Vec3, below: bool) -> Vec<NetLine> {
        let up = cross(x, y);
        // (compared with what the points give before the subtraction: a face drawn in the plane lies in it to the last digits only)
        let size = self.points.iter().flatten().fold(o.iter().fold(0.0f64, |m, v| m.max(v.abs())), |m, v| m.max(v.abs()));
        let near = size * num!(relative.degenerate.net_plane);
        let high: Vec<f64> = self.points.iter().map(|p| dot(sub(*p, o), up)).map(|h| if h.abs() <= near { 0.0 } else { h }).collect();
        let above = |k: u32| if below { high[k as usize] > 0.0 } else { high[k as usize] >= 0.0 };
        // a side that goes through the plane is one point of the lines, whoever uses it
        let mut ids: HashMap<(u32, u32), usize> = HashMap::new();
        let mut places: Vec<[f64; 2]> = vec![];
        let mut goes: Vec<(usize, usize)> = vec![];
        for t in &self.triangles {
            let s = t.map(above);
            if s[0] == s[1] && s[1] == s[2] {
                continue;
            }
            let (mut enter, mut leave) = (0, 0);
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if above(a) == above(b) {
                    continue;
                }
                let key = (a.min(b), a.max(b));
                let id = *ids.entry(key).or_insert_with(|| {
                    let (p, q) = (self.points[key.0 as usize], self.points[key.1 as usize]);
                    let (h, l) = (high[key.0 as usize], high[key.1 as usize]);
                    let f = h / (h - l);
                    let at = [0, 1, 2].map(|k| p[k] + (q[k] - p[k]) * f - o[k]);
                    places.push([dot(at, x), dot(at, y)]);
                    places.len() - 1
                });
                // the triangle turns left seen from outside: the way from where it goes down to where it comes up has the material on its left
                if above(a) { enter = id } else { leave = id }
            }
            goes.push((enter, leave));
        }
        // from piece to piece; open lines first, from their beginnings
        let mut from: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut comes: HashMap<usize, usize> = HashMap::new();
        for (i, g) in goes.iter().enumerate() {
            from.entry(g.0).or_default().push(i);
            *comes.entry(g.1).or_insert(0) += 1;
        }
        let mut starts: Vec<usize> = (0..goes.len()).filter(|i| comes.get(&goes[*i].0).copied().unwrap_or(0) < from[&goes[*i].0].len()).collect();
        starts.extend(0..goes.len());
        let mut used = vec![false; goes.len()];
        let mut out = vec![];
        for s in starts {
            if used[s] {
                continue;
            }
            let (first, mut line, mut at) = (goes[s].0, vec![places[goes[s].0]], s);
            let closed = loop {
                used[at] = true;
                let to = goes[at].1;
                if to == first {
                    break true;
                }
                line.push(places[to]);
                match from.get(&to).and_then(|l| l.iter().find(|i| !used[**i])) {
                    Some(n) => at = *n,
                    None => break false,
                }
            };
            line.dedup();
            while closed && line.len() > 1 && line.first() == line.last() {
                line.pop();
            }
            if line.len() > if closed { 2 } else { 1 } {
                out.push(NetLine { points: line, closed });
            }
        }
        out
    }
}

/// An STL file, binary or text. A corner is a number with 7 digits there: corners that are one point in the file are one point here,
/// others are not drawn together. The normals of the file are not read (many programs write nonsense there)
pub fn read_stl(b: &[u8]) -> Result<Net, String> {
    let count = b.get(80..84).map(|n| u32::from_le_bytes([n[0], n[1], n[2], n[3]]) as usize);
    let binary = count.is_some_and(|n| n.checked_mul(50).and_then(|l| l.checked_add(84)) == Some(b.len()));
    let text = !binary && b.iter().position(|c| !c.is_ascii_whitespace()).is_some_and(|i| b[i..].starts_with(b"solid"));
    let net = if text {
        net_of_text(b)?
    } else {
        let n = count.ok_or("it is too short for an STL file")?;
        let whole = b.len().saturating_sub(84) / 50;
        if whole < n {
            return Err(format!("it says that it holds {n} triangles, but it ends after {whole}"));
        }
        let mut bad = None;
        let net = Net::welded(b[84..].chunks_exact(50).take(n).enumerate().map(|(t, c)| [0, 1, 2].map(|k| [0, 1, 2].map(|j| {
            let i = 12 + 12 * k + 4 * j;
            let v = f64::from(f32::from_le_bytes([c[i], c[i + 1], c[i + 2], c[i + 3]]));
            if !v.is_finite() && bad.is_none() {
                bad = Some(t);
            }
            v
        }))));
        if let Some(t) = bad {
            return Err(format!("triangle {t} has a corner that is no number"));
        }
        net
    };
    if net.triangles.is_empty() {
        return Err(String::from("there is no triangle in it"));
    }
    Ok(net)
}

fn net_of_text(b: &[u8]) -> Result<Net, String> {
    let text = String::from_utf8_lossy(b);
    let (mut all, mut now): (Vec<[Vec3; 3]>, Vec<Vec3>) = (vec![], vec![]);
    for (n, line) in text.lines().enumerate() {
        let mut w = line.split_whitespace();
        match w.next().map(str::to_ascii_lowercase).as_deref() {
            Some("vertex") => {
                let v: Vec<f64> = w.map_while(|x| x.parse().ok()).filter(|x: &f64| x.is_finite()).collect();
                match v[..] {
                    [x, y, z] => now.push([x, y, z]),
                    _ => return Err(format!("line {}: a vertex has three numbers", n + 1)),
                }
            }
            Some("endloop") => match std::mem::take(&mut now)[..] {
                [a, b, c] => all.push([a, b, c]),
                ref v => return Err(format!("line {}: a facet with {} corners, not 3", n + 1, v.len())),
            },
            _ => {}
        }
    }
    if !now.is_empty() {
        return Err(String::from("it ends in the middle of a facet"));
    }
    Ok(Net::welded(all.into_iter()))
}
