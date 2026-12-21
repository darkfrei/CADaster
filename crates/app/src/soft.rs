// paints a canvas with the processor: for pictures without a window (tests) and for a
// computer where the video card cannot be used
use crate::view::Canvas;

fn color(v: &[f32]) -> u32 {
    let f = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
    f(v[3]) << 16 | f(v[4]) << 8 | f(v[5])
}

fn triangle(px: &mut [u32], depth: Option<&mut [f32]>, w: usize, h: usize, v: &[f32]) {
    let (a, b, c) = (&v[0..3], &v[6..9], &v[12..15]);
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
    let mut depth = depth;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (qx, qy) = (x as f32 + 0.5, y as f32 + 0.5);
            let u = ((b[0] - qx) * (c[1] - qy) - (b[1] - qy) * (c[0] - qx)) / area;
            let s = ((c[0] - qx) * (a[1] - qy) - (c[1] - qy) * (a[0] - qx)) / area;
            let t = 1.0 - u - s;
            if u < -1e-4 || s < -1e-4 || t < -1e-4 {
                continue;
            }
            let i = y as usize * w + x as usize;
            if let Some(d) = depth.as_deref_mut() {
                let z = u * a[2] + s * b[2] + t * c[2];
                if z <= d[i] {
                    continue;
                }
                d[i] = z;
            }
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
    for v in c.solid.chunks_exact(18) {
        triangle(px, Some(&mut depth), c.w, c.h, v);
    }
    for v in c.over.chunks_exact(18) {
        triangle(px, None, c.w, c.h, v);
    }
}
