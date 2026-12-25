// small 2d helpers shared by validation and hole insertion

#[allow(dead_code)] pub const TOL: f64 = crate::numbers::DEFAULT.length.same_point.geom_tol;

pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

pub fn seg_point_dist(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, [a[0] + t * d[0], a[1] + t * d[1]])
}

fn orient(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn cross_properly(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let (o1, o2) = (orient(a, b, c), orient(a, b, d));
    let (o3, o4) = (orient(c, d, a), orient(c, d, b));
    ((o1 > 0.0) != (o2 > 0.0)) && ((o3 > 0.0) != (o4 > 0.0)) && o1 != 0.0 && o2 != 0.0 && o3 != 0.0 && o4 != 0.0
}

pub fn seg_seg_dist(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> f64 {
    if cross_properly(a, b, c, d) {
        return 0.0;
    }
    seg_point_dist(a, b, c)
        .min(seg_point_dist(a, b, d))
        .min(seg_point_dist(c, d, a))
        .min(seg_point_dist(c, d, b))
}

pub fn signed_area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    let mut s = 0.0;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        s += a[0] * b[1] - a[1] * b[0];
    }
    0.5 * s
}

/// even-odd test of a point against a closed polygon given as a point list
pub fn point_in_poly(p: &[[f64; 2]], q: [f64; 2]) -> bool {
    let n = p.len();
    let mut inside = false;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        if crosses_ray(a, b, q) {
            inside = !inside;
        }
    }
    inside
}

/// does the segment a-b cross the ray from q to +x (half open rule)
pub fn crosses_ray(a: [f64; 2], b: [f64; 2], q: [f64; 2]) -> bool {
    if (a[1] > q[1]) == (b[1] > q[1]) {
        return false;
    }
    q[0] < a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
}

/// distance between a circle line and a segment: 0 when they cross or touch
pub fn circle_seg_gap(c: [f64; 2], r: f64, a: [f64; 2], b: [f64; 2]) -> f64 {
    let dmin = seg_point_dist(a, b, c);
    let dmax = dist(a, c).max(dist(b, c));
    if dmin > r {
        dmin - r
    } else if dmax < r {
        r - dmax
    } else {
        0.0
    }
}

/// distance between two circle lines: 0 when they cross or touch
pub fn circle_circle_gap(c1: [f64; 2], r1: f64, c2: [f64; 2], r2: f64) -> f64 {
    let d = dist(c1, c2);
    if d > r1 + r2 {
        d - r1 - r2
    } else if d < (r1 - r2).abs() {
        (r1 - r2).abs() - d
    } else {
        0.0
    }
}

pub fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
