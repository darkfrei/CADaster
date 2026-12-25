// paints a canvas with the processor: for pictures without a window (tests) and for a
// computer where the video card cannot be used
use crate::view::Canvas;

fn color(v: &[f32]) -> u32 {
    let f = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    f(v[3]) << 16 | f(v[4]) << 8 | f(v[5])
}

/// how a triangle meets the depth buffer
#[derive(Clone, Copy, PartialEq)]
enum Depth {
    /// hidden by what is nearer, and hides what is farther
    Keep,
    /// hidden by what is nearer, leaves the buffer as it is
    Test,
    /// only where something nearer hides it, leaves the buffer as it is
    Behind,
    /// on top
    Off,
}

fn triangle(px: &mut [u32], depth: &mut [f32], how: Depth, w: usize, h: usize, v: &[f32]) {
    // in f64: a line on a face is only a small part of a pixel nearer than the face
    let [a, b, c] = [0, 6, 12].map(|i| [v[i] as f64, v[i + 1] as f64, v[i + 2] as f64]);
    let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    if area.abs() < 1e-6 {
        return;
    }
    let flat = v[3..6] == v[9..12] && v[3..6] == v[15..18];
    let col = color(v);
    let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as isize;
    let x1 = (a[0].max(b[0]).max(c[0]).ceil() as isize).min(w as isize - 1);
    let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as isize;
    let y1 = (a[1].max(b[1]).max(c[1]).ceil() as isize).min(h as isize - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (qx, qy) = (x as f64 + 0.5, y as f64 + 0.5);
            let u = ((b[0] - qx) * (c[1] - qy) - (b[1] - qy) * (c[0] - qx)) / area;
            let s = ((c[0] - qx) * (a[1] - qy) - (c[1] - qy) * (a[0] - qx)) / area;
            let t = 1.0 - u - s;
            if u < -1e-4 || s < -1e-4 || t < -1e-4 {
                continue;
            }
            let i = y as usize * w + x as usize;
            if how != Depth::Off {
                let z = (u * a[2] + s * b[2] + t * c[2]) as f32;
                if (how != Depth::Behind && z <= depth[i]) || (how == Depth::Behind && z >= depth[i]) {
                    continue;
                }
                if how == Depth::Keep {
                    depth[i] = z;
                }
            }
            let (u, s, t) = (u as f32, s as f32, t as f32);
            px[i] = if flat { col } else { color(&[0.0, 0.0, 0.0, u * v[3] + s * v[9] + t * v[15], u * v[4] + s * v[10] + t * v[16], u * v[5] + s * v[11] + t * v[17]]) };
        }
    }
}

/// px holds 0x00rrggbb, row by row
pub fn paint(c: &Canvas, px: &mut [u32]) {
    match &c.look.gradient {
        Some(g) => g.fill(c.w, c.h, px),
        None => px.fill(c.look.back),
    }
    let mut depth = vec![f32::NEG_INFINITY; c.w * c.h];
    for (list, how) in [(&c.solid, Depth::Keep), (&c.lines, Depth::Test), (&c.ghost, Depth::Behind), (&c.model, Depth::Keep), (&c.over, Depth::Off)] {
        for v in list.chunks_exact(18) {
            triangle(px, &mut depth, how, c.w, c.h, v);
        }
    }
}
