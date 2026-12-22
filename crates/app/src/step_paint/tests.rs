use super::*;
use crate::app::App;
use crate::settings::Settings;
use cadaster_kernel as kernel;

fn close(a: [f64; 3], colour: u32) -> bool {
    (0..3).all(|i| ((a[i] * 255.0).round() as u32) == (colour >> (16 - 8 * i)) & 255)
}

#[test]
fn colours_of_the_solid_and_of_faces_read_back_with_the_kernel() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700; rect from 0 0 to 20 10; extrude height 5").unwrap();
    let node = a.project.owner(a.project.part);
    let crate::project::Kind::Part(d) = &a.project.nodes[node].kind else { panic!("a part") };
    let text = d.part.as_ref().unwrap().step_text("block").into_owned();
    let coloured = painted(&text, Some(0x102030), &[Some(0xff0000), None, Some(0x102030), Some(0x00ff7f)]);
    let tree = kernel::read_step_tree(coloured.as_bytes()).expect("the file reads");
    let p = &tree.parts[0];
    assert!(close(p.colour.expect("a colour of the solid"), 0x102030));
    let mut faces: Vec<(u32, [f64; 3])> = p.face_colours.iter().map(|(f, c)| (f.0, *c)).collect();
    faces.sort_by_key(|f| f.0);
    assert_eq!(faces.len(), 2, "a face of the colour of the body needs no style");
    assert!(faces[0].0 == 0 && close(faces[0].1, 0xff0000));
    assert!(faces[1].0 == 3 && close(faces[1].1, 0x00ff7f));
    // no colour: the file is as the kernel wrote it
    assert_eq!(painted(&text, None, &[None; 6]), text);
}

#[test]
fn a_colour_of_the_person_is_in_the_file_of_a_part_and_of_the_project() {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700; rect from 0 0 to 20 10; extrude height 5").unwrap();
    let name = a.project.name_of(a.project.part);
    assert!(a.run(&format!("color hex #336699 row \"{name}\"")), "{}", a.note);
    let crate::project::Kind::Part(d) = &a.project.nodes[a.project.owner(a.project.part)].kind else { panic!("a part") };
    for text in [step_text(d, &a.lib, &a.set, "one").unwrap(), crate::stepasm::write(&a.project, &a.lib, &a.set, None, "Project", &a.export_turn()).unwrap()] {
        let tree = kernel::read_step_tree(text.as_bytes()).expect("the file reads");
        assert!(close(tree.parts[0].colour.expect("a colour"), 0x336699));
    }
}

// the owner's files (or any folder): every part that opens is written again and read back.
// CADASTER_STEP_COLOURS=<folder> cargo test --release every_colour -- --nocapture
#[test]
fn every_colour_of_the_files_of_a_folder_comes_back() {
    let Ok(dir) = std::env::var("CADASTER_STEP_COLOURS") else { return };
    let (mut files, mut parts, mut bodies, mut faces) = (0, 0, 0, 0);
    let mut wrong = vec![];
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let Ok(tree) = std::fs::read(&path).map_err(drop).and_then(|b| kernel::read_step_tree(&b).map_err(drop)) else { continue };
        files += 1;
        for (k, p) in tree.parts.iter().enumerate() {
            let rgb = |c: [f64; 3]| c.iter().fold(0, |n, v| n << 8 | (v * 255.0).round() as u32);
            let body = p.colour.map(rgb);
            let mut paint = vec![None; p.body.faces.len()];
            p.face_colours.iter().for_each(|(f, c)| paint[f.0 as usize] = Some(rgb(*c)));
            if body.is_none() && paint.iter().all(Option::is_none) {
                continue;
            }
            parts += 1;
            let text = painted(&kernel::write_step(std::slice::from_ref(&p.body), "p", tree.uncertainty), body, &paint);
            let Ok(again) = kernel::read_step_tree(text.as_bytes()) else {
                wrong.push(format!("file {files} part {k}: does not read back"));
                continue;
            };
            let q = &again.parts[0];
            let mut got = vec![None; q.body.faces.len()];
            q.face_colours.iter().for_each(|(f, c)| got[f.0 as usize] = Some(rgb(*c)));
            let shown = |list: &[Option<u32>], under: Option<u32>| list.iter().map(|f| f.or(under)).collect::<Vec<_>>();
            if q.colour.map(rgb) != body || shown(&got, q.colour.map(rgb)) != shown(&paint, body) {
                wrong.push(format!("file {files} part {k}: other colours"));
            }
            bodies += usize::from(body.is_some());
            faces += paint.iter().flatten().count();
        }
    }
    println!("{files} files read, {parts} coloured parts ({bodies} with a body colour, {faces} coloured faces), {} wrong", wrong.len());
    assert!(wrong.is_empty(), "{wrong:?}");
}
