// the body: closed outlines on the XY plane pulled along Z. our own kernel
// (crates/kernel) is used only in this file
use cadaster_kernel as kernel;

#[derive(Clone, Debug)]
pub enum Outline {
    /// corners in order, closed by itself
    Path(Vec<[f64; 2]>),
    Circle([f64; 2], f64),
}

/// a plane in space with a place for a sketch: the origin, U and V in the plane, N out of it
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub o: [f64; 3],
    pub u: [f64; 3],
    pub v: [f64; 3],
    pub n: [f64; 3],
}

pub const WORLD: Frame = Frame { o: [0.0; 3], u: [1.0, 0.0, 0.0], v: [0.0, 1.0, 0.0], n: [0.0, 0.0, 1.0] };

impl Frame {
    /// the point of space at x y of the plane, z above it
    pub fn at(&self, x: f64, y: f64, z: f64) -> [f64; 3] {
        [0, 1, 2].map(|i| self.o[i] + self.u[i] * x + self.v[i] * y + self.n[i] * z)
    }
}

fn unit(v: [f64; 3]) -> [f64; 3] {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-300);
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross2(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

#[derive(Clone)]
pub struct Part {
    pub points: Vec<[f64; 3]>,
    pub triangles: Vec<[u32; 3]>,
    /// for every corner of every triangle the direction out of the body there: one
    /// direction on a flat face, a smooth change on a round one
    pub normals: Vec<[[f32; 3]; 3]>,
    /// which face a triangle belongs to
    pub face_of: Vec<u32>,
    /// the edges of the body as lines through points
    pub edges: Vec<Vec<u32>>,
    pub volume: f64,
    pub faces: usize,
    /// the middle of the body and how far it reaches from there
    pub middle: [f64; 3],
    pub reach: f64,
    step: String,
}

fn area(o: &Outline) -> f64 {
    match o {
        Outline::Circle(_, r) => std::f64::consts::PI * r * r,
        Outline::Path(p) => ((0..p.len()).map(|i| (p[i], p[(i + 1) % p.len()])).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>() / 2.0).abs(),
    }
}

fn convert(o: &Outline) -> kernel::Outline {
    match o {
        Outline::Path(p) => kernel::Outline::Path(p.clone()),
        Outline::Circle(c, r) => kernel::Outline::Circle { center: *c, radius: *r },
    }
}

fn why(r: kernel::Refusal) -> String {
    use kernel::Refusal::*;
    let text = match r {
        NotFinite => "a number is not finite",
        NotPositive => "the height and every radius must be above 0",
        TooFewPoints => "an outline needs at least 3 corners",
        ZeroLengthSide => "two neighbouring corners lie on one spot",
        SelfCrossing => "an outline crosses or touches itself",
        HoleOutside => "an outline lies outside the largest one or crosses it",
        HolesTouch => "two inner outlines touch, cross or lie in each other",
        NotInsideFace => "the outline must lie inside the face, away from its holes",
        TooCloseToEdge => "the outline touches an edge of the face",
        TooDeep => "the cut is as deep as the material there or deeper",
        Unsupported => "this face cannot take material yet",
        _ => "the kernel refused this shape",
    };
    format!("extrude refused: {text}")
}

fn cross(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    let (u, v) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}

// the direction at a corner is the sum over the triangles of the same face that meet there
fn normals(m: &kernel::Mesh) -> Vec<[[f32; 3]; 3]> {
    let mut sum: std::collections::HashMap<(u32, u32), [f64; 3]> = std::collections::HashMap::new();
    for (t, face) in m.triangles.iter().zip(&m.face_of) {
        let n = cross(m.points[t[0] as usize], m.points[t[1] as usize], m.points[t[2] as usize]);
        for p in t {
            let s = sum.entry((*face, *p)).or_insert([0.0; 3]);
            (0..3).for_each(|i| s[i] += n[i]);
        }
    }
    let unit = |v: &[f64; 3]| {
        let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-300);
        [(v[0] / l) as f32, (v[1] / l) as f32, (v[2] / l) as f32]
    };
    m.triangles.iter().zip(&m.face_of).map(|(t, f)| [unit(&sum[&(*f, t[0])]), unit(&sum[&(*f, t[1])]), unit(&sum[&(*f, t[2])])]).collect()
}

/// the largest outline is the outside, the others are holes in it
/// one sketch pulled along the normal of its plane
pub struct Shape {
    pub outlines: Vec<Outline>,
    pub height: f64,
    pub frame: Frame,
    /// false: adds material (the first shape makes the body); true: cuts into it
    pub cut: bool,
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// an outline of a later step in the x y of the first step, and a point of it in space there
fn into_base(o: &Outline, f: &Frame, base: &Frame) -> (kernel::Outline, [f64; 3]) {
    let local = |p: [f64; 2]| {
        let w = f.at(p[0], p[1], 0.0);
        let d = [w[0] - base.o[0], w[1] - base.o[1], w[2] - base.o[2]];
        [dot(d, base.u), dot(d, base.v), dot(d, base.n)]
    };
    match o {
        Outline::Path(p) => {
            let q: Vec<[f64; 3]> = p.iter().map(|p| local(*p)).collect();
            (kernel::Outline::Path(q.iter().map(|p| [p[0], p[1]]).collect()), q[0])
        }
        Outline::Circle(c, r) => {
            let m = local(*c);
            (kernel::Outline::Circle { center: [m[0], m[1]], radius: *r }, local([c[0] + r, c[1]]))
        }
    }
}

// the first shape as a body on the plane z = 0
fn base_body(s: &Shape) -> Result<kernel::Body, String> {
    if s.outlines.is_empty() {
        return Err(String::from("nothing to extrude: draw a closed outline first"));
    }
    let mut order: Vec<usize> = (0..s.outlines.len()).collect();
    order.sort_by(|a, b| area(&s.outlines[*b]).total_cmp(&area(&s.outlines[*a])));
    let holes: Vec<kernel::Outline> = order[1..].iter().map(|&i| convert(&s.outlines[i])).collect();
    kernel::prism(&convert(&s.outlines[order[0]]), &holes, s.height).map_err(why)
}

/// the body of a part: the first shape makes it (its largest outline is the outside, the
/// others are holes), every later shape adds material on a flat face or cuts into one.
/// quality: the chord error as a part of the body size, and its smallest value in mm
pub fn build(shapes: &[Shape], name: &str, quality: [f64; 2]) -> Result<Part, String> {
    let first = shapes.first().ok_or("nothing to build")?;
    let frame = &first.frame;
    let mut body = base_body(first)?;
    for s in &shapes[1..] {
        if s.outlines.is_empty() {
            return Err(String::from("nothing to extrude: draw a closed outline first"));
        }
        if dot(s.frame.n, frame.n).abs() < 1.0 - 1e-9 {
            return Err(String::from("for now material can be added or cut only on faces parallel to the first sketch of the part"));
        }
        for o in &s.outlines {
            let (outline, on) = into_base(o, &s.frame, frame);
            let face = body.face_at(on).ok_or("the outline does not lie on a flat face of this part")?;
            match s.cut {
                true => body.pocket(face, &outline, s.height),
                false => body.boss(face, &outline, s.height),
            }
            .map_err(why)?;
        }
    }
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    let rough = body.mesh(1.0);
    for v in &rough.points {
        for i in 0..3 {
            lo[i] = lo[i].min(v[i]);
            hi[i] = hi[i].max(v[i]);
        }
    }
    let reach = (0..3).map(|i| (hi[i] - lo[i]).powi(2)).sum::<f64>().sqrt() / 2.0;
    let mut mesh = body.mesh((reach * 2.0 * quality[0]).max(quality[1]));
    // the body is built on the plane z = 0 and then stands on its own plane in space
    mesh.points.iter_mut().for_each(|p| *p = frame.at(p[0], p[1], p[2]));
    let m = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0];
    Ok(Part {
        normals: normals(&mesh),
        face_of: mesh.face_of,
        points: mesh.points,
        triangles: mesh.triangles,
        edges: mesh.edges,
        volume: body.volume(),
        faces: body.faces.len(),
        middle: frame.at(m[0], m[1], m[2]),
        reach,
        step: body.step(name),
    })
}

impl Part {
    /// the plane of the face a triangle lies on, its origin in the middle of the face;
    /// None when that face is round
    pub fn face_plane(&self, triangle: usize) -> Option<Frame> {
        let face = self.face_of[triangle];
        let normal = |t: &[u32; 3]| unit(cross(self.points[t[0] as usize], self.points[t[1] as usize], self.points[t[2] as usize]));
        let n = normal(&self.triangles[triangle]);
        let (mut sum, mut count) = ([0.0; 3], 0.0);
        for (t, _) in self.triangles.iter().zip(&self.face_of).filter(|(_, f)| **f == face) {
            let m = normal(t);
            if (0..3).any(|i| (m[i] - n[i]).abs() > 1e-6) {
                return None;
            }
            for p in t {
                (0..3).for_each(|i| sum[i] += self.points[*p as usize][i]);
                count += 1.0;
            }
        }
        // U lies level when it can, so a sketch on a side wall is not tilted
        let up = [0.0, 0.0, 1.0];
        let u = if n[2].abs() > 0.9 { unit([1.0 - n[0] * n[0], -n[0] * n[1], -n[0] * n[2]]) } else { unit(cross2(up, n)) };
        Some(Frame { o: [sum[0] / count, sum[1] / count, sum[2] / count], u, v: cross2(n, u), n })
    }

    /// an edge as (length, middle point, diameter when it is a full circle); the middle of
    /// a circle is its center
    pub fn edge_facts(&self, edge: usize) -> (f64, [f64; 3], Option<f64>) {
        let pts: Vec<[f64; 3]> = self.edges[edge].iter().map(|i| self.points[*i as usize]).collect();
        let d = |a: &[f64; 3], b: &[f64; 3]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
        let closed = pts.len() > 3 && d(&pts[0], &pts[pts.len() - 1]) < 1e-9;
        if closed {
            let n = (pts.len() - 1) as f64;
            let c = [0, 1, 2].map(|i| pts[..pts.len() - 1].iter().map(|p| p[i]).sum::<f64>() / n);
            let r = d(&pts[0], &c);
            if pts.iter().all(|p| (d(p, &c) - r).abs() < 1e-6 * r.max(1.0)) {
                return (std::f64::consts::TAU * r, c, Some(2.0 * r));
            }
        }
        let len: f64 = pts.windows(2).map(|s| d(&s[0], &s[1])).sum();
        // the point half way along the edge
        let (mut left, mut mid) = (len / 2.0, pts[0]);
        for s in pts.windows(2) {
            let l = d(&s[0], &s[1]);
            if left <= l {
                let k = if l > 0.0 { left / l } else { 0.0 };
                mid = [0, 1, 2].map(|i| s[0][i] + (s[1][i] - s[0][i]) * k);
                break;
            }
            left -= l;
        }
        (len, mid, None)
    }

    pub fn step(&self) -> &str {
        &self.step
    }
}
