// tests of the picture renderer, the pictures and atlases that are exported, and the preview of a .cdg
use crate::app::App;
use crate::picture::{self, Camera, Outline, Place, Solid, Style, Triangle};
use crate::picture_export::{grid, parse};
use crate::settings::Settings;

// the reader of the explorer module, as it is
#[path = "../../thumbs/src/cdg.rs"]
#[allow(dead_code)]
mod thumbs_cdg;

const WHITE: Style = Style { background: [255; 3], outline: Outline::Off, grey: true, smooth_deg: 32.0, supersample: 2 };

fn cube(a: f64) -> Vec<Triangle> {
    let p = |i: usize| [if i & 1 > 0 { a } else { -a }, if i & 2 > 0 { a } else { -a }, if i & 4 > 0 { a } else { -a }];
    // each face with its corners counterclockwise seen from outside
    [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].iter().flat_map(|f| [[p(f[0]), p(f[1]), p(f[2])], [p(f[0]), p(f[2]), p(f[3])]]).collect()
}

fn ball(r: f64, around: usize, down: usize) -> Vec<Triangle> {
    use std::f64::consts::{PI, TAU};
    let p = |i: usize, j: usize| {
        let (a, b) = ((i % around) as f64 / around as f64 * TAU, j as f64 / down as f64 * PI);
        [r * b.sin() * a.cos(), r * b.sin() * a.sin(), -r * b.cos()]
    };
    let mut out = vec![];
    for j in 0..down {
        for i in 0..around {
            if j > 0 {
                out.push([p(i, j), p(i + 1, j), p(i + 1, j + 1)]);
            }
            if j + 1 < down {
                out.push([p(i, j), p(i + 1, j + 1), p(i, j + 1)]);
            }
        }
    }
    out
}

fn drawn(triangles: Vec<Triangle>, view: &str, style: &Style, side: usize) -> Vec<u8> {
    let solids = [Solid { triangles, colour: [200, 100, 50] }];
    let camera = Camera::named(view);
    let e = picture::extent(&camera, &solids).unwrap();
    let room = side as f64 * 0.8;
    let place = Place::standing(e, Place::fitting(e[2] - e[0], e[3] - e[1], room, room), [0.0, 0.0, side as f64, side as f64], false);
    picture::render(&solids, &camera, style, side, side, place)
}

fn at(rgb: &[u8], side: usize, x: usize, y: usize) -> [u8; 3] {
    let i = (y * side + x) * 3;
    [rgb[i], rgb[i + 1], rgb[i + 2]]
}

#[test]
fn a_cube_has_a_ground_three_greys_and_sharp_edges() {
    let rgb = drawn(cube(10.0), "corner", &WHITE, 200);
    assert_eq!(rgb.len(), 200 * 200 * 3);
    assert_eq!(at(&rgb, 200, 2, 2), [255; 3]);
    // the top, the left wall and the right wall: each of one grey; the light comes from the left
    let mut count = std::collections::HashMap::new();
    rgb.chunks(3).filter(|p| p[0] != 255).for_each(|p| *count.entry(p[0]).or_insert(0) += 1);
    let mut most: Vec<(u8, i32)> = count.into_iter().collect();
    most.sort_by_key(|x| -x.1);
    assert!(most[..3].iter().all(|x| x.1 > 1000), "{most:?}");
    assert!(rgb.chunks(3).all(|p| p[0] == p[1] && p[1] == p[2]));
    let value = |x, y| at(&rgb, 200, x, y)[0];
    let (top, left, right) = (value(100, 55), value(60, 115), value(150, 115));
    assert!(top > left && left > right + 50, "{top} {left} {right}");
    // seen from the front it is a square of one grey
    let front = drawn(cube(10.0), "front", &WHITE, 100);
    let inside = at(&front, 100, 50, 50);
    assert!((12..88).all(|x| at(&front, 100, x, 50) == inside && at(&front, 100, x, 30) == inside));
    assert_eq!(at(&front, 100, 5, 50), [255; 3]);
}

#[test]
fn a_ball_is_smooth_and_outlined() {
    let rgb = drawn(ball(10.0, 24, 12), "front", &WHITE, 200);
    let row: Vec<u8> = (30..170).map(|x| at(&rgb, 200, x, 100)[0]).collect();
    // lighter at the left, and no step although the triangles are large
    assert!(row[20] > row[120], "{} {}", row[20], row[120]);
    assert!(row.windows(2).all(|w| w[0].abs_diff(w[1]) < 8), "{row:?}");
    // with no smoothing the facets show
    let flat = drawn(ball(10.0, 24, 12), "front", &Style { smooth_deg: 0.0, ..WHITE }, 200);
    assert!((30..169).any(|x| at(&flat, 200, x, 100)[0].abs_diff(at(&flat, 200, x + 1, 100)[0]) >= 8));
    // the silhouette: a dark line around, none without the setting
    let lined = drawn(ball(10.0, 48, 24), "front", &Style { outline: Outline::Silhouette, ..WHITE }, 200);
    let first = |p: &[u8]| (0..200).find(|&x| at(p, 200, x, 100)[0] < 250).unwrap();
    let x = first(&lined);
    assert!((x..x + 2).any(|x| at(&lined, 200, x, 100)[0] < 50), "{:?}", at(&lined, 200, x, 100));
    assert_eq!(at(&lined, 200, 100, 100), at(&drawn(ball(10.0, 48, 24), "front", &WHITE, 200), 200, 100, 100));
    let plain = drawn(ball(10.0, 48, 24), "front", &WHITE, 200);
    assert!(plain.chunks(3).all(|p| p[0] > 25));
}

#[test]
fn edges_colours_and_ground_are_settings() {
    let dark = |p: &[u8]| p.chunks(3).filter(|p| p[0] < 30).count();
    let around = drawn(cube(10.0), "corner", &Style { outline: Outline::Silhouette, ..WHITE }, 200);
    let edges = drawn(cube(10.0), "corner", &Style { outline: Outline::Edges, ..WHITE }, 200);
    assert!(dark(&edges) > dark(&around) + 100, "{} {}", dark(&edges), dark(&around));
    let part = drawn(cube(10.0), "corner", &Style { grey: false, background: [0, 0, 80], ..WHITE }, 100);
    assert_eq!(at(&part, 100, 1, 1), [0, 0, 80]);
    let c = at(&part, 100, 50, 50);
    assert!(c[0] > c[1] && c[1] > c[2], "{c:?}");
}

#[test]
fn the_words_of_the_command() {
    let w = parse(r#"atlas file a rows "Ribbed vase" B.1 columns 4 names off scale each size 300"#).unwrap();
    assert_eq!((w.atlas, w.file.as_str(), w.rows.clone()), (true, "a.png", vec![String::from("Ribbed vase"), String::from("B.1")]));
    assert_eq!((w.columns, w.names, w.each, w.size), (Some(4), Some(false), Some(true), Some(300)));
    let w = parse(r#"file "my pictures/x.PNG" row A size 2048 view front"#).unwrap();
    assert_eq!((w.file.as_str(), w.size, w.view.as_deref()), ("my pictures/x.PNG", Some(2048), Some("front")));
    for wrong in ["", "x.png", "file", "file x row", "file x columns 3", "file x size 3", "file x view up", "atlas file x scale two", "atlas file x columns 0", "file x more 1"] {
        assert!(parse(wrong).is_err(), "{wrong}");
    }
    assert_eq!(grid(60, 12, 430), (12, 5, 250, 430));
    assert_eq!(grid(5, 12, 430), (5, 1, 250, 430));
    assert_eq!(grid(13, 4, 860), (4, 4, 500, 860));
}

fn app(script: &str) -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    for line in script.split(';').map(str::trim).filter(|l| !l.is_empty()) {
        assert!(a.run(line), "{line}: {}", a.note);
    }
    a
}

fn temp(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("cadaster-picture-{}-{name}", std::process::id()))
}

fn read(path: &std::path::Path) -> (usize, usize, Vec<u8>) {
    crate::mcp::unpng(&std::fs::read(path).unwrap()).unwrap()
}

#[test]
fn pictures_and_atlases_are_written() {
    let mut a = app("up axis z; part name Low; sketch xy; rect from 0 0 to 20 20; extrude height 10; part name Tall; sketch xy; rect from 40 0 to 60 20; extrude height 60");
    let file = temp("one.png");
    let log = a.project_text();
    assert!(a.run(&format!("picture file \"{}\" row Low size 200", file.display())), "{}", a.note);
    assert!(a.note.contains("200 x 200, 1 part, 12 triangles") || a.note.contains("200 x 200, 1 part, "), "{}", a.note);
    assert_eq!((read(&file).0, read(&file).1), (200, 200));
    assert_eq!(a.project_text(), log);
    assert!(a.run(&format!("picture atlas file \"{}\" columns 2", file.display())), "{}", a.note);
    let (w, h, rgb) = read(&file);
    let low = (0..380).find(|&y| (0..250).any(|x| rgb[(y * 500 + x) * 3] < 240)).unwrap();
    assert!((w, h) == (500, 430) && a.note.contains("2 parts, 2 x 1 cells of 250 x 430, all at one scale"), "{w} {h} {}", a.note);
    // at one scale the tall part is tall: the first dark row of each cell
    let top = |rgb: &[u8], cell: usize| (0..380).find(|&y| (cell * 250..cell * 250 + 250).any(|x| rgb[(y * 500 + x) * 3] < 240)).unwrap();
    assert!(top(&rgb, 0) > top(&rgb, 1) + 100, "{} {}", top(&rgb, 0), top(&rgb, 1));
    // the names under them
    let named = |rgb: &[u8]| (390..430).any(|y| (0..500).any(|x| rgb[(y * 500 + x) * 3] < 100));
    assert!(named(&rgb));
    assert!(a.run(&format!("picture atlas file \"{}\" columns 2 names off scale each", file.display())), "{}", a.note);
    let (_, _, rgb) = read(&file);
    // each at its own scale: the low part fills its cell, so it reaches higher than before
    assert!(a.note.contains("each at a scale of its own") && top(&rgb, 0) < low, "{} {low}", top(&rgb, 0));
    // a selected row alone; a name that is none
    assert!(a.run("select row Tall") && a.run(&format!("picture file \"{}\" size 64", file.display())) && a.note.contains("1 part"), "{}", a.note);
    assert!(!a.run("picture file x row Nothing") && a.note.starts_with("! "), "{}", a.note);
    let _ = std::fs::remove_file(file);
}

#[test]
fn the_preview_is_kept_and_read() {
    let mut a = app("part name Block; sketch xy; rect from 0 0 to 40 30; extrude height 20");
    let bytes = a.full_bytes();
    let file = temp("kept.cdg");
    std::fs::write(&file, &bytes).unwrap();
    let (w, h, rgb) = crate::fullfile::preview(&file).unwrap();
    assert_eq!((w, h), (256, 256));
    assert_eq!(&rgb[..3], &[255, 255, 255]);
    assert!(rgb.chunks(3).all(|p| p[0] == p[1] && p[1] == p[2]));
    // the module of the explorer reads the same picture, from the beginning of the file alone
    let need = |n: usize| thumbs_cdg::needed(&bytes[..n]).unwrap();
    let mut have = 0;
    while need(have) > have {
        have = need(have);
    }
    assert!(have < bytes.len());
    let p = thumbs_cdg::picture(&bytes[..have]).unwrap();
    assert_eq!((p.width, p.height), (256, 256));
    assert!(p.bgra.chunks(4).zip(rgb.chunks(3)).all(|(a, b)| a == [b[2], b[1], b[0], 255]));
    let small = thumbs_cdg::shrunk(p, 96);
    assert_eq!((small.width, small.height, small.bgra.len()), (96, 96, 96 * 96 * 4));
    // hurt or cut off files are refused, never a panic
    for n in 0..have {
        assert!(thumbs_cdg::picture(&bytes[..n]).is_err(), "{n}");
    }
    for k in 0..have {
        let mut x = bytes[..have].to_vec();
        x[k] ^= 0x55;
        let _ = thumbs_cdg::picture(&x);
    }
    // the old look on request
    assert!(a.run("set files.preview_look view"), "{}", a.note);
    std::fs::write(&file, a.full_bytes()).unwrap();
    assert_ne!(&crate::fullfile::preview(&file).unwrap().2[..3], &[255, 255, 255]);
    let _ = std::fs::remove_file(file);
}

#[test]
fn the_panel_and_the_list() {
    let mut a = app("part name Block; sketch xy; rect from 0 0 to 40 30; extrude height 20");
    a.key(crate::picture_export::KEY);
    assert_eq!(crate::panels::now(&a).map(|p| p.name), Some("picture"));
    let c = crate::panels::corner(&a);
    let _ = a.frame();
    // the first box says one or atlas; a click turns it
    a.script(&format!("click {} {}", c.0 + 130.0, c.1 + 40.0)).unwrap();
    assert_eq!(a.set.s("picture.what"), "atlas");
    a.script("set files.dialog typed; key enter").unwrap();
    assert!(a.note.contains("Project-atlas.png") && crate::panels::now(&a).is_none(), "{}", a.note);
    let made = crate::places::export_file(&a.folder(), "Project-atlas.png");
    assert!(made.is_file());
    let _ = std::fs::remove_file(made);
}

// how long a part of 100000 triangles takes (run by name with --nocapture)
#[test]
fn time_of_a_large_part() {
    let triangles = ball(50.0, 318, 159);
    let n = triangles.len();
    assert!(n > 99_000 && n < 102_000, "{n}");
    for side in [512, 2048] {
        let start = std::time::Instant::now();
        let rgb = drawn(triangles.clone(), "corner", &Style { outline: Outline::Silhouette, ..WHITE }, side);
        let drew = start.elapsed().as_secs_f64();
        let png = crate::mcp::png(side, side, &rgb);
        println!("{n} triangles at {side}: drawn in {drew:.3} s, packed as PNG in {:.3} s", start.elapsed().as_secs_f64() - drew);
        assert!(!png.is_empty());
    }
}
