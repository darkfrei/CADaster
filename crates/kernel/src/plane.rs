//! Geometry in a plane: points and directions are `[f64; 2]`. THE shared place for such helpers: look here before
//! writing one, and add a missing one here. Space is in [`crate::space`]; this module uses nothing of it.
//! Lengths are what the caller gives (in the program: mm). Nothing here refuses: see each degenerate case.
//!
//! | name                | what it returns                                                   |
//! |---------------------|-------------------------------------------------------------------|
//! | `add`, `sub`        | sum, difference                                                   |
//! | `scale`             | a direction times a number                                        |
//! | `dot`               | scalar product                                                    |
//! | `cross`             | the one number of the vector product (left turn > 0)              |
//! | `len`               | length of a direction (by `hypot`)                                |
//! | `dist`              | distance of two points (by squares and root)                      |
//! | `unit`              | the direction with length one                                     |
//! | `left`              | the direction turned a quarter to the left                        |
//! | `along`             | point plus `t` times a direction                                  |
//! | `mix`               | the point at share `t` of the way from a to b                     |
//! | `orient`            | on which side of the line a -> b a point lies                     |
//! | `seg_point_dist`    | distance of a point from a stretch                                |
//! | `seg_seg_dist`      | distance of two stretches                                         |
//! | `signed_area`       | area of an outline, plus when it runs counter-clockwise           |
//! | `point_in_poly`     | is a point inside an outline (even-odd)                           |
//! | `crosses_ray`       | does a stretch cross the ray from a point to +x                   |
//! | `circle_seg_gap`    | gap between a circle line and a stretch                           |
//! | `circle_circle_gap` | gap between two circle lines                                      |

/// The sum a + b. Nothing is degenerate.
///
/// ```
/// use cadaster_kernel::plane::add;
/// assert_eq!(add([1.0, 2.0], [3.0, 4.0]), [4.0, 6.0]);
/// ```
#[inline]
pub fn add(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] + b[0], a[1] + b[1]]
}

/// The difference a - b: the direction from b to a. Zero when the points are equal.
///
/// ```
/// use cadaster_kernel::plane::sub;
/// assert_eq!(sub([3.0, 4.0], [1.0, 1.0]), [2.0, 3.0]);
/// ```
#[inline]
pub fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

/// The direction a times the number s. Zero for s = 0, turned round for s < 0.
///
/// ```
/// use cadaster_kernel::plane::scale;
/// assert_eq!(scale([1.0, -2.0], 3.0), [3.0, -6.0]);
/// ```
#[inline]
pub fn scale(a: [f64; 2], s: f64) -> [f64; 2] {
    [a[0] * s, a[1] * s]
}

/// The scalar product of two directions. Zero when they are square to each other or one of them is zero.
///
/// ```
/// use cadaster_kernel::plane::dot;
/// assert_eq!(dot([1.0, 2.0], [3.0, 4.0]), 11.0);
/// ```
#[inline]
pub fn dot(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}

/// The vector product's one number: positive when b lies to the left of a. Zero when they are parallel or one is zero.
///
/// ```
/// use cadaster_kernel::plane::cross;
/// assert_eq!(cross([1.0, 0.0], [0.0, 1.0]), 1.0);
/// ```
#[inline]
pub fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// The length of a direction, by `hypot` (no overflow on the way). Zero for the zero direction.
/// It may differ from [`dist`] of the same two points in the last bit.
///
/// ```
/// use cadaster_kernel::plane::len;
/// assert_eq!(len([3.0, 4.0]), 5.0);
/// ```
#[inline]
pub fn len(a: [f64; 2]) -> f64 {
    a[0].hypot(a[1])
}

/// The distance of two points, as the root of the sum of the squares. Zero when they are equal.
///
/// ```
/// use cadaster_kernel::plane::dist;
/// assert_eq!(dist([1.0, 1.0], [4.0, 5.0]), 5.0);
/// ```
#[inline]
pub fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// The direction of a with length one. For a zero length both numbers are NaN (no guard): ask before.
///
/// ```
/// use cadaster_kernel::plane::unit;
/// assert_eq!(unit([0.0, 2.0]), [0.0, 1.0]);
/// ```
#[inline]
pub fn unit(a: [f64; 2]) -> [f64; 2] {
    let l = len(a);
    [a[0] / l, a[1] / l]
}

/// The direction turned a quarter to the left (counter-clockwise), of the same length. Zero stays zero.
///
/// ```
/// use cadaster_kernel::plane::left;
/// assert_eq!(left([2.0, 1.0]), [-1.0, 2.0]);
/// ```
#[inline]
pub fn left(d: [f64; 2]) -> [f64; 2] {
    [-d[1], d[0]]
}

/// The point p moved t times the direction d (a length along d when d has length one). p when d is zero.
///
/// ```
/// use cadaster_kernel::plane::along;
/// assert_eq!(along([1.0, 1.0], [1.0, 0.0], 3.0), [4.0, 1.0]);
/// ```
#[inline]
pub fn along(p: [f64; 2], d: [f64; 2], t: f64) -> [f64; 2] {
    [p[0] + t * d[0], p[1] + t * d[1]]
}

/// The point at share t of the way from a to b (0 gives a, 1 gives b, outside that it goes on). a when a = b.
///
/// ```
/// use cadaster_kernel::plane::mix;
/// assert_eq!(mix([0.0, 0.0], [4.0, 2.0], 0.5), [2.0, 1.0]);
/// ```
#[inline]
pub fn mix(a: [f64; 2], b: [f64; 2], t: f64) -> [f64; 2] {
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
}

/// Twice the signed area of the triangle a b c: positive when c lies left of the line a -> b, zero when the three
/// lie on one line (or two are equal). Plain rounding, no tolerance.
///
/// ```
/// use cadaster_kernel::plane::orient;
/// assert_eq!(orient([0.0, 0.0], [1.0, 0.0], [0.0, 1.0]), 1.0);
/// ```
#[inline]
pub fn orient(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The distance of the point p from the stretch a-b. The distance from a when the stretch has no length.
///
/// ```
/// use cadaster_kernel::plane::seg_point_dist;
/// assert_eq!(seg_point_dist([0.0, 0.0], [4.0, 0.0], [2.0, 3.0]), 3.0);
/// ```
pub fn seg_point_dist(a: [f64; 2], b: [f64; 2], p: [f64; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l2 = d[0] * d[0] + d[1] * d[1];
    let t = if l2 > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l2).clamp(0.0, 1.0) } else { 0.0 };
    dist(p, [a[0] + t * d[0], a[1] + t * d[1]])
}

fn cross_properly(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> bool {
    let (o1, o2) = (orient(a, b, c), orient(a, b, d));
    let (o3, o4) = (orient(c, d, a), orient(c, d, b));
    ((o1 > 0.0) != (o2 > 0.0)) && ((o3 > 0.0) != (o4 > 0.0)) && o1 != 0.0 && o2 != 0.0 && o3 != 0.0 && o4 != 0.0
}

/// The distance of the stretches a-b and c-d: zero when they cross or touch. A stretch of no length is a point.
///
/// ```
/// use cadaster_kernel::plane::seg_seg_dist;
/// assert_eq!(seg_seg_dist([0.0, 0.0], [4.0, 0.0], [0.0, 2.0], [4.0, 2.0]), 2.0);
/// ```
pub fn seg_seg_dist(a: [f64; 2], b: [f64; 2], c: [f64; 2], d: [f64; 2]) -> f64 {
    if cross_properly(a, b, c, d) {
        return 0.0;
    }
    seg_point_dist(a, b, c)
        .min(seg_point_dist(a, b, d))
        .min(seg_point_dist(c, d, a))
        .min(seg_point_dist(c, d, b))
}

/// The area of the closed outline p: positive counter-clockwise, negative clockwise. Zero for fewer than three points.
///
/// ```
/// use cadaster_kernel::plane::signed_area;
/// assert_eq!(signed_area(&[[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]]), 2.0);
/// ```
pub fn signed_area(p: &[[f64; 2]]) -> f64 {
    let n = p.len();
    let mut s = 0.0;
    for i in 0..n {
        let (a, b) = (p[i], p[(i + 1) % n]);
        s += a[0] * b[1] - a[1] * b[0];
    }
    0.5 * s
}

/// Is q inside the closed outline p (even-odd rule). False for an empty outline; a point ON the outline may answer
/// either way: ask the distance first where that matters.
///
/// ```
/// use cadaster_kernel::plane::point_in_poly;
/// assert!(point_in_poly(&[[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]], [0.5, 0.5]));
/// ```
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

/// Does the stretch a-b cross the ray from q to +x (half open rule). False for a stretch parallel to x.
///
/// ```
/// use cadaster_kernel::plane::crosses_ray;
/// assert!(crosses_ray([1.0, -1.0], [1.0, 1.0], [0.0, 0.0]));
/// ```
#[inline]
pub fn crosses_ray(a: [f64; 2], b: [f64; 2], q: [f64; 2]) -> bool {
    if (a[1] > q[1]) == (b[1] > q[1]) {
        return false;
    }
    q[0] < a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])
}

/// The gap between the circle line (c, r) and the stretch a-b: zero when they cross or touch. A stretch of no length
/// is a point.
///
/// ```
/// use cadaster_kernel::plane::circle_seg_gap;
/// assert_eq!(circle_seg_gap([0.0, 0.0], 1.0, [3.0, -1.0], [3.0, 1.0]), 2.0);
/// ```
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

/// The gap between the circle lines (c1, r1) and (c2, r2): zero when they cross or touch; also for equal circles.
///
/// ```
/// use cadaster_kernel::plane::circle_circle_gap;
/// assert_eq!(circle_circle_gap([0.0, 0.0], 1.0, [5.0, 0.0], 1.0), 3.0);
/// ```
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
