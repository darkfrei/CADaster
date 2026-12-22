// corpus tool for changes of read parts (used by tools/check_cuts.py).
//   cuts_try plan in.step            prints the fixed set of operations for the FIRST part of
//                                    the file, one per line, placed from the part's own geometry
//   cuts_try run in.step "op" out    makes one operation, prints one line of JSON, writes the
//                                    result as STEP to `out`
//   cuts_try part in.step out        writes the first part alone
//   cuts_try pair a.step b.step fuse|cut 0|1 out   two parts, the second moved into the first
//                                    (1: turned too); writes out (result) and out.b (the second)
//   cuts_try mirror in.step out      writes it mirrored in a slanted plane
// An operation:  label route face cut|fuse tool...      (world coordinates, mm)
//   cyl  o(3) d(3) r h             from o along d, length h
//   box  o(3) x(3) z(3) a b c      a corner, two directions, three lengths
//   bore o(3) d(3) n (t r)*n       a profile round the line from o along d
use cadaster_kernel::*;
use std::collections::HashSet;

type P2 = [f64; 2];

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn add(a: Vec3, b: Vec3, s: f64) -> Vec3 {
    [a[0] + s * b[0], a[1] + s * b[1], a[2] + s * b[2]]
}
fn sub(a: Vec3, b: Vec3) -> Vec3 {
    add(a, b, -1.0)
}
fn unit(a: Vec3) -> Vec3 {
    let l = dot(a, a).sqrt();
    a.map(|v| v / l)
}
fn frame(n: Vec3) -> (Vec3, Vec3) {
    let s = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let u = unit(cross(s, n));
    (u, cross(n, u))
}
fn seg_dist(p: P2, a: P2, b: P2) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0] * d[0] + d[1] * d[1];
    let t = if l > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / l).clamp(0.0, 1.0) } else { 0.0 };
    (p[0] - a[0] - t * d[0]).hypot(p[1] - a[1] - t * d[1])
}

struct Part {
    body: Body,
    mesh: Mesh,
    lo: Vec3,
    hi: Vec3,
    unc: f64,
}

fn load(path: &str) -> Result<Part, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let m = read_step(&bytes).map_err(|e| e.to_string())?;
    let body = m.solids[0].body.clone();
    // (a very coarse chord can be refused by the mesher on small round faces)
    let rough = [1.0, 0.1, 0.01].iter().find_map(|&c| body.mesh_checked(c).ok()).ok_or("mesh")?;
    let size = |m: &Mesh| {
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in &m.points {
            for i in 0..3 {
                lo[i] = lo[i].min(p[i]);
                hi[i] = hi[i].max(p[i]);
            }
        }
        (lo, hi)
    };
    let (lo, hi) = size(&rough);
    let d = dot(sub(hi, lo), sub(hi, lo)).sqrt();
    let mesh = body.mesh_checked_rel((d * 0.0004).max(0.005), MESH_REL).map_err(|e| format!("mesh {e:?}"))?;
    let (lo, hi) = size(&mesh);
    Ok(Part { body, mesh, lo, hi, unc: m.uncertainty })
}

// where the ray p + t d (t > 1e-3) meets the mesh, sorted
fn hits(m: &Mesh, p: Vec3, d: Vec3) -> Vec<f64> {
    let mut out = Vec::new();
    for t in &m.triangles {
        let [a, b, c] = t.map(|i| m.points[i as usize]);
        let (e1, e2) = (sub(b, a), sub(c, a));
        let h = cross(d, e2);
        let k = dot(e1, h);
        if k.abs() < 1e-14 {
            continue;
        }
        let s = sub(p, a);
        let u = dot(s, h) / k;
        let q = cross(s, e1);
        let v = dot(d, q) / k;
        if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
            let t = dot(e2, q) / k;
            if t > 1e-3 {
                out.push(t);
            }
        }
    }
    out.sort_by(|a, b| a.partial_cmp(b).unwrap());
    out
}

struct Spot {
    face: usize,
    o: Vec3,
    n: Vec3,
    x: Vec3,
    clear: f64,
}

// two places inside a flat face: the one farthest from its edges, and one about half as far
fn spots(p: &Part, fi: usize) -> Vec<Spot> {
    let f = &p.body.faces[fi];
    let Surface::Plane { origin, normal } = &f.surface else { return vec![] };
    let n = unit(*normal);
    let (u, v) = frame(n);
    let mut lines: Vec<(P2, P2)> = Vec::new();
    let mut long = (0.0, u);
    for &(e, _) in std::iter::once(&f.outer).chain(&f.inner).flatten() {
        let q: Vec<P2> = p.mesh.edges[e.0 as usize].iter().map(|&i| sub(p.mesh.points[i as usize], *origin)).map(|q| [dot(q, u), dot(q, v)]).collect();
        lines.extend(q.windows(2).map(|w| (w[0], w[1])));
        if let Edge::Line { from, to } = &p.body.edges[e.0 as usize] {
            let d = sub(p.body.vertices[to.0 as usize], p.body.vertices[from.0 as usize]);
            let l = dot(d, d).sqrt();
            if l > long.0 + 1e-6 {
                long = (l, unit(d));
            }
        }
    }
    let (mut lo, mut hi) = ([f64::MAX; 2], [f64::MIN; 2]);
    for (a, _) in &lines {
        for i in 0..2 {
            lo[i] = lo[i].min(a[i]);
            hi[i] = hi[i].max(a[i]);
        }
    }
    let k = 48;
    let mut all: Vec<(f64, P2)> = Vec::new();
    for i in 0..k {
        for j in 0..k {
            let q = [lo[0] + (hi[0] - lo[0]) * (i as f64 + 0.37) / k as f64, lo[1] + (hi[1] - lo[1]) * (j as f64 + 0.41) / k as f64];
            let inside = lines.iter().filter(|(a, b)| (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1])).count() % 2 == 1;
            if inside {
                all.push((lines.iter().map(|(a, b)| seg_dist(q, *a, *b)).fold(f64::MAX, f64::min), q));
            }
        }
    }
    let Some(&best) = all.iter().max_by(|a, b| a.0.partial_cmp(&b.0).unwrap()) else { return vec![] };
    let Some(&other) = all.iter().min_by(|a, b| (a.0 - 0.5 * best.0).abs().partial_cmp(&(b.0 - 0.5 * best.0).abs()).unwrap()) else { return vec![] };
    let x = unit(sub(long.1, n.map(|c| c * dot(n, long.1))));
    [best, other].iter().map(|(c, q)| Spot { face: fi, o: add(add(*origin, u, q[0]), v, q[1]), n, x, clear: *c }).collect()
}

fn plan(p: &Part) -> Vec<String> {
    let s3 = |v: Vec3| format!("{:?} {:?} {:?}", v[0], v[1], v[2]);
    let size = sub(p.hi, p.lo);
    let far = dot(size, size).sqrt();
    // the flat faces by the area of their triangles
    let mut area = vec![0.0; p.body.faces.len()];
    for (t, &f) in p.mesh.triangles.iter().zip(&p.mesh.face_of) {
        let [a, b, c] = t.map(|i| p.mesh.points[i as usize]);
        let w = cross(sub(b, a), sub(c, a));
        area[f as usize] += dot(w, w).sqrt() / 2.0;
    }
    let mut flat: Vec<usize> = (0..area.len()).filter(|&i| matches!(p.body.faces[i].surface, Surface::Plane { .. })).collect();
    flat.sort_by(|a, b| area[*b].partial_cmp(&area[*a]).unwrap().then(a.cmp(b)));
    let usable: Vec<Vec<Spot>> = flat.iter().map(|&f| spots(p, f)).filter(|s| s.len() == 2 && s[0].clear > 0.2).take(60).collect();
    let mut chosen: Vec<usize> = vec![0, usable.len() / 4, usable.len() / 2];
    let mut seen = HashSet::new();
    chosen.retain(|k| *k < usable.len() && seen.insert(*k));
    let mut out = Vec::new();
    for (rank, &k) in chosen.iter().enumerate() {
        for (at, s) in usable[k].iter().enumerate() {
            if at == 1 && rank > 0 {
                continue;
            }
            let tag = format!("{rank}{}", if at == 0 { "m" } else { "s" });
            let (c, f) = (s.clear, s.face);
            let down = s.n.map(|v| -v);
            let wall = hits(&p.mesh, s.o, down);
            let over = hits(&p.mesh, s.o, s.n);
            let Some(&thick) = wall.first() else { continue };
            let gap = wall.get(1).map_or(far, |x| x - thick);
            let above = over.first().map_or(1.0, |x| (0.4 * x).min(1.0));
            let room = over.first().map_or(far, |x| 0.5 * x);
            let y = cross(s.n, s.x);
            let r = 0.4 * c;
            out.push(format!("a{tag} pocket {f} cut cyl {} {} {:?} {:?}", s3(s.o), s3(down), r, 0.5 * thick));
            let top = add(s.o, s.n, above);
            out.push(format!("b{tag} drill {f} cut cyl {} {} {:?} {:?}", s3(top), s3(down), r, 2.0 * far + above));
            let (ha, hb) = (0.5 * c, 0.3 * c);
            // the corner of the pocket box lies on its floor
            let corner = |z: f64| add(add(add(s.o, s.x, -ha), y, -hb), s.n, z);
            out.push(format!("c{tag} pocket {f} cut box {} {} {} {:?} {:?} {:?}", s3(corner(-0.5 * thick)), s3(s.x), s3(s.n), 2.0 * ha, 2.0 * hb, 0.5 * thick));
            if at == 0 {
                let h = (2.0 * c).min(room);
                out.push(format!("d{tag}r boss {f} fuse cyl {} {} {:?} {:?}", s3(s.o), s3(s.n), r, h));
                out.push(format!("d{tag}b boss {f} fuse box {} {} {} {:?} {:?} {:?}", s3(corner(0.0)), s3(s.x), s3(s.n), 2.0 * ha, 2.0 * hb, h));
            }
            let after = (0.5 * gap).min(1.0);
            let (big, small) = (0.5 * c, 0.25 * c);
            out.push(format!("g{tag} bore {f} cut bore {} {} 4 {:?} {:?} {:?} {:?} {:?} {:?} {:?} {:?}", s3(s.o), s3(down), -above, big, 0.4 * thick, big, 0.4 * thick, small, thick + after, small));
        }
    }
    // boxes over two opposite corners: 40 % of the size, sticking out by 10 %
    let (ex, ez) = ([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let side = size.map(|v| 0.4 * v);
    let one = add(p.lo, size, -0.1);
    let two = sub(add(p.hi, size, 0.1), side);
    for (k, o) in [one, two].iter().enumerate() {
        out.push(format!("e{k} combine - cut box {} {} {} {:?} {:?} {:?}", s3(*o), s3(ex), s3(ez), side[0], side[1], side[2]));
    }
    // the upper half away, along each axis
    for i in 0..3 {
        let mut o = add(p.lo, size, -0.2);
        o[i] = 0.5 * (p.lo[i] + p.hi[i]);
        let mut l = size.map(|v| 1.4 * v);
        l[i] = 0.7 * size[i];
        out.push(format!("f{} combine - cut box {} {} {} {:?} {:?} {:?}", ["x", "y", "z"][i], s3(o), s3(ex), s3(ez), l[0], l[1], l[2]));
    }
    out
}

fn run(p: &Part, op: &str) -> Result<Body, String> {
    let w: Vec<&str> = op.split_whitespace().collect();
    let (route, face, how, tool) = (w[1], w[2], w[3], w[4]);
    let v: Vec<f64> = w[5..].iter().map(|x| x.parse().expect("number")).collect();
    let v3 = |k: usize| [v[k], v[k + 1], v[k + 2]];
    let say = |e: Refusal| format!("{e:?}");
    let mut body = p.body.clone();
    // CUTS_LOCAL=1: every operation by the local boolean with a tool body, no direct code
    let route = if std::env::var_os("CUTS_LOCAL").is_some() { "local" } else { route };
    match route {
        "local" => {
            let (o, d) = (v3(0), v3(3));
            let t = match tool {
                "cyl" => prism(&Outline::Circle { center: [0.0; 2], radius: v[6] }, &[], v[7]).map_err(say)?.placed(o, frame(d).0, frame(d).1, d),
                "box" => prism(&Outline::Path(vec![[0.0, 0.0], [v[9], 0.0], [v[9], v[10]], [0.0, v[10]]]), &[], v[11]).map_err(say)?.placed(o, d, cross(v3(6), d), v3(6)),
                _ => {
                    let q = &v[7..];
                    let mut l = vec![[0.0, q[0]]];
                    l.extend(q.chunks(2).map(|c| [c[1], c[0]]));
                    l.push([0.0, q[q.len() - 2]]);
                    revolve(&l).map_err(say)?.placed(o, frame(d).0, frame(d).1, d)
                }
            }
            .map_err(say)?;
            let c = change(&body, &t, if how == "cut" { Combine::Cut } else { Combine::Fuse }).map_err(|e| if e.refusal == Refusal::Pieces { "Pieces".into() } else { format!("{:?}: {}", e.refusal, e.text) })?;
            Ok(c.body)
        }
        "drill" => {
            body.drill(v3(0), v3(3), v[6], 0.0, v[7]).map_err(say).and_then(|n| if n == 0 { Err("nothing cut".into()) } else { Ok(body) })
        }
        "bore" => {
            let prof: Vec<P2> = v[7..].chunks(2).map(|c| [c[0], c[1]]).collect();
            body.bore(v3(0), v3(3), &prof).map_err(say).and_then(|n| if n == 0 { Err("nothing cut".into()) } else { Ok(body) })
        }
        "pocket" | "boss" => {
            // as the app does it: the body is turned until the face looks up
            let f: usize = face.parse().expect("face");
            let Surface::Plane { normal, .. } = &body.faces[f].surface else { return Err("not flat".into()) };
            let n = unit(*normal);
            let (o, x, outline, len) = if tool == "cyl" {
                (v3(0), frame(n).0, Outline::Circle { center: [0.0; 2], radius: v[6] }, v[7])
            } else {
                let o = if how == "cut" { add(v3(0), n, v[11]) } else { v3(0) };
                (o, v3(3), Outline::Path(vec![[0.0, 0.0], [v[9], 0.0], [v[9], v[10]], [0.0, v[10]]]), v[11])
            };
            let y = cross(n, x);
            let row = |i: usize| [x[i], y[i], n[i]];
            let at = [-dot(o, x), -dot(o, y), -dot(o, n)];
            let mut b = body.placed(at, row(0), row(1), row(2)).map_err(say)?;
            for f in &mut b.faces {
                if let Surface::Plane { normal: a, .. } | Surface::Cylinder { axis: a, .. } | Surface::Cone { axis: a, .. } = &mut f.surface {
                    a.iter_mut().filter(|x| x.abs() < 1e-14).for_each(|x| *x = 0.0);
                }
            }
            let id = FaceId(f as u32);
            if how == "cut" { b.pocket(id, &outline, len) } else { b.boss(id, &outline, len) }.map_err(say)?;
            b.placed(o, x, y, n).map_err(say)
        }
        "combine" => {
            let t = prism(&Outline::Path(vec![[0.0, 0.0], [v[9], 0.0], [v[9], v[10]], [0.0, v[10]]]), &[], v[11]).map_err(say)?;
            let (x, z) = (v3(3), v3(6));
            let t = t.placed(v3(0), x, cross(z, x), z).map_err(say)?;
            combine(&body, &t, Combine::Cut).map_err(say)
        }
        _ => Err("route".into()),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let part = match load(&a[2]) {
        Ok(p) => p,
        Err(e) => {
            println!("{{\"ok\":false,\"why\":\"not read: {}\"}}", e.replace(['"', '\\'], "'"));
            return;
        }
    };
    match a[1].as_str() {
        "plan" => plan(&part).iter().for_each(|l| println!("{l}")),
        "pair" => {
            let other = match load(&a[3]) {
                Ok(p) => p,
                Err(e) => return println!("{{\"ok\":false,\"why\":\"{e}\"}}"),
            };
            let (x, y, z) = if a[5] == "1" {
                let z = unit([0.3, -0.2, 0.9]);
                let x = unit(cross([0.1, 1.0, 0.2], z));
                (x, cross(z, x), z)
            } else {
                ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0])
            };
            // the middle of the second a third of the size of the first away from its middle
            let mid = |p: &Part| [0, 1, 2].map(|i| 0.5 * (p.lo[i] + p.hi[i]));
            let (m, n) = (mid(&part), mid(&other));
            let at = [0, 1, 2].map(|i| m[i] + [0.31, 0.27, 0.33][i] * (part.hi[i] - part.lo[i]) - n[0] * x[i] - n[1] * y[i] - n[2] * z[i]);
            let b = other.body.placed(at, x, y, z).expect("place");
            let t = std::time::Instant::now();
            let how = if a[4] == "fuse" { Combine::Fuse } else { Combine::Cut };
            let r = change(&part.body, &b, how);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            std::fs::write(format!("{}.b", a[6]), write_step(&[b], "second", other.unc)).expect("write");
            match r {
                Ok(c) => {
                    std::fs::write(&a[6], write_step(&[c.body.clone()], "pair", part.unc.max(other.unc))).expect("write");
                    println!("{{\"ok\":true,\"vol\":{:e},\"ms\":{ms:.0}}}", c.body.volume_checked().unwrap_or(f64::NAN));
                }
                Err(e) => println!("{{\"ok\":false,\"kind\":\"{:?}\",\"why\":\"{}\",\"ms\":{ms:.0}}}", e.refusal, e.text),
            }
        }
        // the mirrored part (for the judge), and whether the kernel's own mesher shows every face
        "mirror" => {
            let m = part.body.mesh(0.01);
            let mut seen = HashSet::new();
            let once = m.triangles.iter().all(|t| (0..3).all(|k| seen.insert((t[k], t[(k + 1) % 3])))) && seen.iter().all(|&(x, y)| seen.contains(&(y, x)));
            let shown = m.face_of.iter().collect::<HashSet<_>>().len();
            let mid = [0, 1, 2].map(|i| 0.5 * (part.lo[i] + part.hi[i]));
            let r = part.body.mirrored(mid, unit([1.0, 0.7, 0.4]));
            if let Ok(b) = &r {
                std::fs::write(&a[3], write_step(&[b.clone()], "mirrored", part.unc)).expect("write");
            }
            let vol = |b: &Body| b.volume_measured().map_or(f64::NAN, |m| m.value);
            println!("{{\"old_mesh_closed\":{once},\"faces\":{},\"shown\":{shown},\"mirrored\":\"{}\",\"off\":\"{:e}\"}}", part.body.faces.len(), r.as_ref().map_or_else(|e| format!("{e:?}"), |_| "ok".into()), r.as_ref().map_or(f64::NAN, |b| vol(b) / vol(&part.body) - 1.0));
        }
        "part" => std::fs::write(&a[3], write_step(&[part.body.clone()], "part", part.unc)).expect("write"),
        "run" => {
            let t = std::time::Instant::now();
            let r = run(&part, &a[3]);
            let ms = t.elapsed().as_secs_f64() * 1e3;
            match r {
                Ok(b) => {
                    // what the app needs of the result: a measure and a picture
                    let size = dot(sub(part.hi, part.lo), sub(part.hi, part.lo)).sqrt();
                    let vol = b.volume_measured();
                    let was = part.body.volume_measured().map_or(f64::NAN, |m| m.value);
                    let mesh = b.mesh_checked_rel((size * 0.0004).max(0.005), MESH_REL).map(|m| {
                        let mut seen = HashSet::new();
                        let closed = m.triangles.iter().all(|t| (0..3).all(|k| seen.insert((t[k], t[(k + 1) % 3])))) && seen.iter().all(|&(x, y)| seen.contains(&(y, x)));
                        let mv: f64 = m.triangles.iter().map(|t| t.map(|i| m.points[i as usize])).map(|[a, b, c]| dot(sub(a, part.lo), cross(sub(b, part.lo), sub(c, part.lo))) / 6.0).sum();
                        (closed, mv)
                    });
                    std::fs::write(&a[4], write_step(&[b.clone()], "cut", part.unc)).expect("write");
                    println!(
                        "{{\"ok\":true,\"check\":{},\"was\":{was:e},\"vol\":{},\"closing\":{},\"mesh_closed\":{},\"mesh_vol\":{},\"faces\":{},\"ms\":{ms:.1}}}",
                        b.check().is_ok(),
                        vol.map_or("null".into(), |v| format!("{:e}", v.value)),
                        vol.map_or("null".into(), |v| format!("{:e}", v.closing)),
                        mesh.as_ref().is_ok_and(|m| m.0),
                        mesh.as_ref().map_or("null".into(), |m| format!("{:e}", m.1)),
                        b.faces.len()
                    );
                }
                Err(e) => println!("{{\"ok\":false,\"why\":\"{e}\",\"ms\":{ms:.1}}}"),
            }
        }
        _ => {}
    }
}
