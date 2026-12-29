//! Geometry in space: points and directions are `[f64; 3]`. THE shared place for such helpers: look here before
//! writing one, and add a missing one here. The plane is in [`crate::plane`]; the same idea has the same name there.
//! Lengths are what the caller gives (in the program: mm). Nothing here refuses: see each degenerate case.
//!
//! | name         | what it returns                                             |
//! |--------------|-------------------------------------------------------------|
//! | `add`, `sub` | sum, difference                                             |
//! | `scale`      | a direction times a number                                  |
//! | `dot`        | scalar product                                              |
//! | `cross`      | vector product                                              |
//! | `len`        | length of a direction                                       |
//! | `dist`       | distance of two points                                      |
//! | `unit`       | the direction with length one                               |
//! | `along`      | point plus `t` times a direction                            |
//! | `mix`        | the point at share `t` of the way from a to b (any count)   |
//! | `angle`      | the angle between two directions                            |
//! | `lift`       | a point of the plane at a height                            |
//! | `boxes_apart`| is there more than a margin between two boxes               |
//! | `tri_normal` | the normal of a triangle, as long as twice its area         |

/// The sum a + b. Nothing is degenerate.
///
/// ```
/// use cadaster_kernel::space::add;
/// assert_eq!(add([1.0, 2.0, 3.0], [1.0, 1.0, 1.0]), [2.0, 3.0, 4.0]);
/// ```
#[inline]
pub fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// The difference a - b: the direction from b to a. Zero when the points are equal.
///
/// ```
/// use cadaster_kernel::space::sub;
/// assert_eq!(sub([3.0, 4.0, 5.0], [1.0, 1.0, 1.0]), [2.0, 3.0, 4.0]);
/// ```
#[inline]
pub fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// The direction a times the number s. Zero for s = 0, turned round for s < 0.
///
/// ```
/// use cadaster_kernel::space::scale;
/// assert_eq!(scale([1.0, -2.0, 0.5], 2.0), [2.0, -4.0, 1.0]);
/// ```
#[inline]
pub fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// The scalar product of two directions. Zero when they are square to each other or one of them is zero.
///
/// ```
/// use cadaster_kernel::space::dot;
/// assert_eq!(dot([1.0, 2.0, 3.0], [4.0, 5.0, 6.0]), 32.0);
/// ```
#[inline]
pub fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The vector product a x b: square to both, by the right hand. Zero when they are parallel or one is zero.
///
/// ```
/// use cadaster_kernel::space::cross;
/// assert_eq!(cross([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
/// ```
#[inline]
pub fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The length of a direction. Zero for the zero direction.
///
/// ```
/// use cadaster_kernel::space::len;
/// assert_eq!(len([2.0, 3.0, 6.0]), 7.0);
/// ```
#[inline]
pub fn len(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

/// The distance of two points. Zero when they are equal.
///
/// ```
/// use cadaster_kernel::space::dist;
/// assert_eq!(dist([1.0, 1.0, 1.0], [3.0, 4.0, 7.0]), 7.0);
/// ```
#[inline]
pub fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = sub(a, b);
    dot(d, d).sqrt()
}

/// The direction of a with length one. For a zero length all numbers are NaN (no guard): ask before.
///
/// ```
/// use cadaster_kernel::space::unit;
/// assert_eq!(unit([0.0, 0.0, 2.0]), [0.0, 0.0, 1.0]);
/// ```
#[inline]
pub fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

/// The point p moved t times the direction d (a length along d when d has length one). p when d is zero.
///
/// ```
/// use cadaster_kernel::space::along;
/// assert_eq!(along([1.0, 1.0, 1.0], [0.0, 0.0, 1.0], 3.0), [1.0, 1.0, 4.0]);
/// ```
#[inline]
pub fn along(p: [f64; 3], d: [f64; 3], t: f64) -> [f64; 3] {
    std::array::from_fn(|i| p[i] + t * d[i])
}

/// The point at share t of the way from a to b (0 gives a, 1 gives b, outside that it goes on). a when a = b.
///
/// ```
/// use cadaster_kernel::space::mix;
/// assert_eq!(mix([0.0, 0.0, 0.0], [4.0, 2.0, 6.0], 0.5), [2.0, 1.0, 3.0]);
/// ```
/// The count of numbers is free: with `[f64; 4]` it mixes control points that carry their weight.
#[inline]
pub fn mix<const N: usize>(a: [f64; N], b: [f64; N], t: f64) -> [f64; N] {
    std::array::from_fn(|i| a[i] + t * (b[i] - a[i]))
}

/// The normal of the triangle a b c, NOT of length one: (b - a) x (c - a), as long as twice the area, towards the
/// side from which the corners run counter-clockwise. Zero when the three lie on one line.
///
/// ```
/// use cadaster_kernel::space::tri_normal;
/// assert_eq!(tri_normal([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]), [0.0, 0.0, 1.0]);
/// ```
#[inline]
pub fn tri_normal(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> [f64; 3] {
    cross(sub(b, a), sub(c, a))
}

/// The angle between two directions, 0 to pi, whatever their lengths. With a zero direction it is 0 or pi by the
/// signs of the zeros: ask before.
///
/// ```
/// use cadaster_kernel::space::angle;
/// assert_eq!(angle([1.0, 0.0, 0.0], [0.0, 2.0, 0.0]), std::f64::consts::FRAC_PI_2);
/// ```
#[inline]
pub fn angle(a: [f64; 3], b: [f64; 3]) -> f64 {
    len(cross(a, b)).atan2(dot(a, b))
}

/// The point p of the plane at the height z. Nothing is degenerate.
///
/// ```
/// use cadaster_kernel::space::lift;
/// assert_eq!(lift([1.0, 2.0], 3.0), [1.0, 2.0, 3.0]);
/// ```
#[inline]
pub fn lift(p: [f64; 2], z: f64) -> [f64; 3] {
    [p[0], p[1], z]
}

/// Is there more than m between two boxes, each given by its lowest and its highest corner, along one of the axes.
/// False for boxes that touch (m = 0) or overlap; an empty box (lowest +inf, highest -inf) is apart from every finite box.
///
/// ```
/// use cadaster_kernel::space::boxes_apart;
/// let (a, b, c) = ([0.0; 3], [1.0; 3], [3.0; 3]);
/// assert!(boxes_apart((&a, &b), (&c, &c), 1.0) && !boxes_apart((&a, &b), (&c, &c), 2.0));
/// ```
#[inline]
pub fn boxes_apart(a: (&[f64; 3], &[f64; 3]), b: (&[f64; 3], &[f64; 3]), m: f64) -> bool {
    (0..3).any(|k| a.0[k] > b.1[k] + m || b.0[k] > a.1[k] + m)
}
