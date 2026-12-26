// THE PICTURE RENDERER: triangles in, a picture out. No window, no video card, no interface in the picture: it works
// under --run. It makes the picture a .cdg file keeps and the pictures and atlases that are exported (picture_export.rs).
//
//   normals    every corner gets the mean normal of the triangles around its point that are flatter against its own
//              triangle than picture.smooth_deg: round walls look round, sharp edges stay sharp
//   camera     parallel projection; the up axis of the picture is z (the caller turns the bodies so that they stand)
//   light      one light from the upper left and a little light from the viewer
//   depth      a depth buffer; drawn picture.supersample times larger and scaled down
//   outline    dark lines at the silhouette and where the depth jumps; with `Edges` also along sharp edges
//
// Lengths are mm; a "solid" is a list of triangles, each three points.
use std::collections::HashMap;

pub(crate) type Triangle = [[f64; 3]; 3];

/// one body and the colour it has in the project
pub(crate) struct Solid {
    pub triangles: Vec<Triangle>,
    pub colour: [u8; 3],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Outline {
    Off,
    /// the silhouette and the places where one wall stands before another
    Silhouette,
    /// the same and the sharp edges
    Edges,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Style {
    pub background: [u8; 3],
    pub outline: Outline,
    /// every body grey; false: in its colour
    pub grey: bool,
    pub smooth_deg: f64,
    pub supersample: usize,
}

/// the named views; the first is the one of the pictures: from the corner, a little above
pub(crate) const VIEWS: [&str; 7] = ["corner", "front", "back", "left", "right", "top", "bottom"];

#[derive(Clone, Copy)]
pub(crate) struct Camera {
    pub right: [f64; 3],
    pub up: [f64; 3],
    /// the direction the viewer looks in
    pub forward: [f64; 3],
    light: [f64; 3],
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt();
    if l > 0.0 { a.map(|x| x / l) } else { [0.0, 0.0, 1.0] }
}

impl Camera {
    /// azimuth: where the viewer stands, degrees from +x towards +y; elevation: how far above
    fn at(azimuth: f64, elevation: f64) -> Camera {
        let (a, e) = (azimuth.to_radians(), elevation.to_radians());
        let forward = [-e.cos() * a.cos(), -e.cos() * a.sin(), -e.sin()];
        // (from the azimuth, so that it holds when the viewer stands right above)
        let right = [-a.sin(), a.cos(), 0.0];
        let up = unit(cross(right, forward));
        let light = unit([0, 1, 2].map(|k| -0.55 * forward[k] - 0.65 * right[k] + 0.5 * up[k]));
        Camera { right, up, forward, light }
    }

    pub(crate) fn named(view: &str) -> Camera {
        match view {
            "front" => Camera::at(-90.0, 0.0),
            "back" => Camera::at(90.0, 0.0),
            "left" => Camera::at(180.0, 0.0),
            "right" => Camera::at(0.0, 0.0),
            "top" => Camera::at(-90.0, 90.0),
            "bottom" => Camera::at(-90.0, -90.0),
            _ => Camera::at(-62.0, 24.0),
        }
    }

    /// where a point lies on the picture plane: to the right, upwards, both in mm
    pub(crate) fn plane(&self, p: [f64; 3]) -> [f64; 2] {
        [dot(p, self.right), dot(p, self.up)]
    }
}

/// the box of the solids on the picture plane: least right, least up, most right, most up; None: there is no triangle
pub(crate) fn extent(camera: &Camera, solids: &[Solid]) -> Option<[f64; 4]> {
    let mut e = [f64::MAX, f64::MAX, f64::MIN, f64::MIN];
    for p in solids.iter().flat_map(|s| s.triangles.iter().flatten()) {
        let q = camera.plane(*p);
        e = [e[0].min(q[0]), e[1].min(q[1]), e[2].max(q[0]), e[3].max(q[1])];
    }
    (e[0] <= e[2]).then_some(e)
}

/// for every corner of every triangle its normal: the mean (weighted by area) of the normals of the triangles that meet at
/// that point and turn against this one by less than `smooth_deg`; and the normal of every triangle itself
#[allow(clippy::type_complexity)]
fn normals(triangles: &[Triangle], smooth_deg: f64) -> (Vec<[[f32; 3]; 3]>, Vec<[f32; 3]>) {
    let area: Vec<[f64; 3]> = triangles.iter().map(|t| cross(sub(t[1], t[0]), sub(t[2], t[0]))).collect();
    let flat: Vec<[f64; 3]> = area.iter().map(|n| unit(*n)).collect();
    // points that are one point: the same place to a millionth of the size
    let size = triangles.iter().flatten().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let grain = (size * num!(length.zero_edge.model_normals)).max(num!(length.zero_edge.model));
    let key = |p: &[f64; 3]| p.map(|v| (v / grain).round() as i64);
    let mut at: HashMap<[i64; 3], u32> = HashMap::with_capacity(triangles.len());
    let ids: Vec<[u32; 3]> = triangles.iter().map(|t| [0, 1, 2].map(|k| {
        let n = at.len() as u32;
        *at.entry(key(&t[k])).or_insert(n)
    })).collect();
    // around every point the directions that occur there, each once with its summed area (a fan on a flat face is one)
    let mut around: Vec<Vec<([i16; 3], [f64; 3])>> = vec![vec![]; at.len()];
    for (t, corners) in ids.iter().enumerate() {
        let way = flat[t].map(|v| (v * num!(output.rounding.model_edge_line)).round() as i16);
        for &p in corners {
            let list = &mut around[p as usize];
            match list.iter_mut().find(|d| d.0 == way) {
                Some(d) => (0..3).for_each(|k| d.1[k] += area[t][k]),
                None => list.push((way, area[t])),
            }
        }
    }
    let limit = smooth_deg.clamp(0.0, 180.0).to_radians().cos();
    let corners = ids.iter().enumerate().map(|(t, c)| c.map(|p| {
        let mut sum = [0.0; 3];
        for (_, n) in &around[p as usize] {
            if dot(unit(*n), flat[t]) > limit {
                (0..3).for_each(|k| sum[k] += n[k]);
            }
        }
        let n = if dot(sum, sum) > 0.0 { unit(sum) } else { flat[t] };
        n.map(|v| v as f32)
    })).collect();
    (corners, flat.iter().map(|n| n.map(|v| v as f32)).collect())
}

/// where the picture plane lies on the picture: pixel x = x0 + right * scale, pixel y = y0 - up * scale
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    pub scale: f64,
    pub x0: f64,
    pub y0: f64,
}

impl Place {
    /// the box fitted into the pixels from (left, top) to (right, bottom) at this scale: centred across; `bottom_up`: standing
    /// on the bottom line, else centred
    pub(crate) fn standing(e: [f64; 4], scale: f64, area: [f64; 4], bottom_up: bool) -> Place {
        let x0 = (area[0] + area[2]) / 2.0 - (e[0] + e[2]) / 2.0 * scale;
        let y0 = if bottom_up { area[3] + e[1] * scale } else { (area[1] + area[3]) / 2.0 + (e[1] + e[3]) / 2.0 * scale };
        Place { scale, x0, y0 }
    }

    /// the largest scale at which a box of this width and height (mm) fits into these pixels
    pub(crate) fn fitting(wide: f64, high: f64, pixels_wide: f64, pixels_high: f64) -> f64 {
        (pixels_wide / wide.max(num!(guard.division.defeature))).min(pixels_high / high.max(num!(guard.division.defeature)))
    }
}

/// the most points that are drawn (the large picture)
#[allow(dead_code)] const MOST_POINTS: usize = cadaster_kernel::numbers::DEFAULT.limit.most.model_most_points as usize * 8192;

/// a picture of the solids: rows of red green blue, w x h
pub(crate) fn render(solids: &[Solid], camera: &Camera, style: &Style, w: usize, h: usize, place: Place) -> Vec<u8> {
    let mut ss = style.supersample.clamp(1, 4);
    while ss > 1 && w * h * ss * ss > (int!(limit.most.model_most_points, usize) * 8192) {
        ss -= 1;
    }
    let (big_w, big_h) = (w * ss, h * ss);
    let scale = place.scale * ss as f64;
    let (x0, y0) = (place.x0 * ss as f64, place.y0 * ss as f64);
    let near = solids.iter().flat_map(|s| s.triangles.iter().flatten()).fold(f64::MAX, |m, p| m.min(dot(*p, camera.forward)));
    let mut depth = vec![f32::INFINITY; big_w * big_h];
    let mut shade = vec![0f32; big_w * big_h];
    let mut who = vec![u32::MAX; big_w * big_h];
    // of every triangle: the colour of its body and its own normal
    let mut body: Vec<u32> = vec![];
    let mut faces: Vec<[f32; 3]> = vec![];
    for (s, solid) in solids.iter().enumerate() {
        let (corners, flat) = normals(&solid.triangles, style.smooth_deg);
        for (t, n) in solid.triangles.iter().zip(&corners) {
            let id = body.len() as u32;
            body.push(s as u32);
            let p = t.map(|q| [x0 + dot(q, camera.right) * scale, y0 - dot(q, camera.up) * scale]);
            let z = t.map(|q| dot(q, camera.forward) - near);
            let d = (p[1][1] - p[2][1]) * (p[0][0] - p[2][0]) + (p[2][0] - p[1][0]) * (p[0][1] - p[2][1]);
            if d.abs() < num!(guard.division.mesh_columns_free) {
                continue;
            }
            // a triangle seen from behind (an open body, or one wound the other way) is lit as its front
            let turned = flat_of(t, camera) > 0.0;
            let light = n.map(|c| {
                let mut c = [c[0] as f64, c[1] as f64, c[2] as f64];
                if turned {
                    c = c.map(|v| -v);
                }
                0.12 + 0.72 * dot(c, camera.light).clamp(0.0, 1.0) + 0.10 * (-dot(c, camera.forward)).clamp(0.0, 1.0)
            });
            let low = p.iter().fold([f64::MAX; 2], |m, q| [m[0].min(q[0]), m[1].min(q[1])]);
            let high = p.iter().fold([f64::MIN; 2], |m, q| [m[0].max(q[0]), m[1].max(q[1])]);
            let (xa, xb) = ((low[0] - 0.5).ceil().max(0.0) as usize, (high[0] - 0.5).floor().min(big_w as f64 - 1.0));
            let (ya, yb) = ((low[1] - 0.5).ceil().max(0.0) as usize, (high[1] - 0.5).floor().min(big_h as f64 - 1.0));
            if xb < xa as f64 || yb < ya as f64 {
                continue;
            }
            let (xb, yb) = (xb as usize, yb as usize);
            // the weights of the first two corners change evenly along a row
            let (ax, ay) = ((p[1][1] - p[2][1]) / d, (p[2][0] - p[1][0]) / d);
            let (bx, by) = ((p[2][1] - p[0][1]) / d, (p[0][0] - p[2][0]) / d);
            for y in ya..=yb {
                let dy = y as f64 + 0.5 - p[2][1];
                let dx = xa as f64 + 0.5 - p[2][0];
                let (mut a, mut b) = (ax * dx + ay * dy, bx * dx + by * dy);
                let row = y * big_w;
                for x in xa..=xb {
                    let c = 1.0 - a - b;
                    if a >= -num!(param.inside.model_render) && b >= -num!(param.inside.model_render) && c >= -num!(param.inside.model_render) {
                        let deep = (a * z[0] + b * z[1] + c * z[2]) as f32;
                        if deep < depth[row + x] {
                            depth[row + x] = deep;
                            shade[row + x] = (a * light[0] + b * light[1] + c * light[2]) as f32;
                            who[row + x] = id;
                        }
                    }
                    a += ax;
                    b += bx;
                }
            }
        }
        faces.extend(flat);
    }
    let lines = if style.outline == Outline::Off { vec![] } else { outline(&depth, &who, &faces, big_w, big_h, ss, style, scale, w.max(h)) };
    // scaled down: every point of the picture is the mean of ss x ss
    let back = style.background.map(|v| v as f32);
    let mut out = Vec::with_capacity(w * h * 3);
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0f32; 3];
            for v in 0..ss {
                for u in 0..ss {
                    let i = (y * ss + v) * big_w + x * ss + u;
                    let c = if who[i] == u32::MAX {
                        back
                    } else {
                        let value = if lines.get(i).copied().unwrap_or(false) { 0.05 } else { shade[i] };
                        match style.grey {
                            true => [(value * 255.0).clamp(0.0, 255.0); 3],
                            false => solids[body[who[i] as usize] as usize].colour.map(|k| (k as f32 * value / 0.7).clamp(0.0, 255.0)),
                        }
                    };
                    (0..3).for_each(|k| sum[k] += c[k]);
                }
            }
            out.extend(sum.map(|s| (s / (ss * ss) as f32 + 0.5) as u8));
        }
    }
    out
}

// above 0: the triangle is seen from behind
fn flat_of(t: &Triangle, camera: &Camera) -> f64 {
    dot(unit(cross(sub(t[1], t[0]), sub(t[2], t[0]))), camera.forward) - num!(angle.sharp_edge.model_flat_of)
}

// which points of the large picture lie on a line
#[allow(clippy::too_many_arguments)]
fn outline(depth: &[f32], who: &[u32], faces: &[[f32; 3]], w: usize, h: usize, ss: usize, style: &Style, scale: f64, side: usize) -> Vec<bool> {
    // a jump: the depth bends by more than so many points of the large picture
    let jump = (9.0 / scale) as f32;
    let sharp = style.smooth_deg.to_radians().cos() as f32;
    let mut line = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            if who[i] == u32::MAX {
                continue;
            }
            // across, then down
            for (at, last, step) in [(x, w - 1, 1), (y, h - 1, w)] {
                if at == 0 || at == last {
                    continue;
                }
                let (a, b) = (i - step, i + step);
                if who[a] == u32::MAX || who[b] == u32::MAX {
                    line[i] = true;
                    continue;
                }
                if (depth[a] - 2.0 * depth[i] + depth[b]).abs() > jump {
                    line[i] = true;
                }
                if style.outline == Outline::Edges {
                    let (m, n) = (faces[who[i] as usize], faces[who[b] as usize]);
                    if m[0] * n[0] + m[1] * n[1] + m[2] * n[2] < sharp {
                        line[i] = true;
                    }
                }
            }
        }
    }
    // wide enough for the size of the picture: one point of it at 1024, two at 2048
    let wide = ss * ((side + 512) / 1024).max(1);
    for step in [1, w] {
        for _ in 1..wide {
            for i in (step..line.len()).rev() {
                if line[i - step] && who[i] != u32::MAX {
                    line[i] = true;
                }
            }
        }
    }
    line
}

/// ASCII text in black (or white on a dark ground), its middle at `middle`, its top at `top`, `high` pixels high, with the
/// bold letters of the program. A name that is too wide is made smaller, then cut
pub(crate) fn write(rgb: &mut [u8], w: usize, h: usize, text: &str, middle: f64, top: f64, high: f64, widest: f64, ink: u8) {
    let mut letters: Vec<u8> = text.chars().map(|c| if (' '..='~').contains(&c) { c as u8 } else { b'?' }).collect();
    let mut unit_size = high / 16.0;
    if letters.len() as f64 * 8.0 * unit_size > widest {
        unit_size = (widest / (letters.len() as f64 * 8.0)).max(high / 16.0 * 0.6);
    }
    let room = (widest / (8.0 * unit_size)).floor() as usize;
    if letters.len() > room && room > 2 {
        letters.truncate(room - 2);
        letters.extend(*b"..");
    }
    let left = middle - letters.len() as f64 * 4.0 * unit_size;
    let top = top + (high - 16.0 * unit_size) / 2.0;
    for (n, ch) in letters.iter().enumerate() {
        let glyph = crate::view::glyph(*ch, true);
        let gx = left + n as f64 * 8.0 * unit_size;
        for y in (top.floor().max(0.0) as usize)..((top + 16.0 * unit_size).ceil().max(0.0) as usize).min(h) {
            for x in (gx.floor().max(0.0) as usize)..((gx + 8.0 * unit_size).ceil().max(0.0) as usize).min(w) {
                // how much of the pixel the letter covers: 4 x 4 places in it
                let mut lit = 0;
                for s in 0..16 {
                    let u = (x as f64 + ((s % 4) as f64 + 0.5) / 4.0 - gx) / unit_size;
                    let v = (y as f64 + ((s / 4) as f64 + 0.5) / 4.0 - top) / unit_size;
                    if (0.0..8.0).contains(&u) && (0.0..16.0).contains(&v) && glyph[v as usize] >> (7 - u as usize) & 1 == 1 {
                        lit += 1;
                    }
                }
                if lit > 0 {
                    for c in &mut rgb[(y * w + x) * 3..][..3] {
                        *c = ((*c as u32 * (16 - lit) + ink as u32 * lit + 8) / 16) as u8;
                    }
                }
            }
        }
    }
}
