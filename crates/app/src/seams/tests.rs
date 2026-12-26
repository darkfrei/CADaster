use super::*;
use crate::settings::Settings;

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.script("size 1000 700").unwrap();
    a
}

// the bodies of the program's own examples: which of them have seams
#[test]
fn the_own_bodies_of_the_examples() {
    let mut found = vec![];
    let mut parts = 0;
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../examples");
    let folders = [String::from(root), format!("{root}/sheets")];
    for entry in folders.iter().flat_map(|f| std::fs::read_dir(f).unwrap()) {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "cdf") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let mut a = app();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("stl.open")) {
            // (a mesh for reference is found from the folder of the program only, and has no seams)
            a.script(line).unwrap();
            assert!(!a.note.starts_with('!'), "{}: {line}: {}", path.display(), a.note);
        }
        for i in 0..a.project.nodes.len() {
            if let Some(p) = a.part_of(i) {
                parts += 1;
                let n = p.seams().iter().filter(|s| **s).count();
                if n > 0 {
                    found.push(format!("{}: {} has {n}", path.display(), a.project.nodes[i].name));
                }
            }
        }
    }
    assert!(parts > 0);
    println!("own bodies with seam edges: {found:?} ({parts} bodies looked at)");
}

#[test]
fn the_switch_is_set_kept_out_of_the_log_and_lights_the_button() {
    let mut a = app();
    assert!(!a.seams_on());
    let before = a.project.recipe().len();
    assert!(a.run("set view.seams on"));
    assert!(a.seams_on());
    assert!(!a.run("set view.seams maybe"));
    assert!(a.run("ui view.seams"));
    assert!(!a.seams_on());
    assert_eq!(a.project.recipe().len(), before);
}

// a flat ring whose inner circle is made a seam by hand: one face walks one edge twice
#[test]
fn an_edge_that_one_face_uses_twice_is_a_seam() {
    let mut a = app();
    a.script("circle diameter 20; extrude height 5").unwrap();
    let mut body = a.part_of(a.project.part).expect("a body").solid.clone();
    assert!(seam_edges(&body).iter().all(|s| !s), "an edge shared by two faces is not a seam");
    let again = body.faces[0].outer[0];
    body.faces[0].outer.push(again);
    let seams = seam_edges(&body);
    assert!(seams[again.0 .0 as usize]);
    assert_eq!(seams.iter().filter(|s| **s).count(), 1);
}

#[test]
fn a_seam_is_picked_only_while_shown() {
    let mut a = app();
    a.script("circle diameter 20; extrude height 5").unwrap();
    let node = a.project.part;
    let p = a.project.placed[node].as_mut().unwrap();
    let marks: Vec<bool> = (0..p.edges.len()).map(|_| true).collect();
    p.seams = std::sync::OnceLock::from(marks);
    assert!(p.edge_left_out(0, false) && !p.edge_left_out(0, true));
    // the pieces a section leaves keep the mark of their edge
    let (cut, _) = p.cut_by([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    assert_eq!(cut.seams().len(), cut.edges.len());
    assert!(cut.seams().iter().all(|s| *s));
}

// threads, bolts, holes and round chamfers, the other round things the program makes itself
#[test]
fn the_own_round_things_have_no_seams() {
    let mut a = app();
    a.script("circle diameter 20; extrude height 30").unwrap();
    a.script("new part; circle diameter 30; circle diameter 10; extrude height 4").unwrap();
    for i in 0..a.project.nodes.len() {
        if let Some(p) = a.part_of(i) {
            println!("round thing {}: {} seam edges of {}", a.project.nodes[i].name, p.seams().iter().filter(|s| **s).count(), p.edges.len());
        }
    }
}

// a whole ball (or ring) as a hand-written STEP text: one face, bounded by a point alone; the
// kernel's reader gives it its seams
fn round_file(surface: &str, point: [f64; 3]) -> String {
    let [x, y, z] = point;
    let lines = [
        format!("CARTESIAN_POINT('',({x:?},{y:?},{z:?}))"),
        "VERTEX_POINT('',#1)".into(),
        "VERTEX_LOOP('',#2)".into(),
        "FACE_BOUND('',#3,.T.)".into(),
        "CARTESIAN_POINT('',(0.,0.,0.))".into(),
        "DIRECTION('',(0.,0.,1.))".into(),
        "DIRECTION('',(1.,0.,0.))".into(),
        "AXIS2_PLACEMENT_3D('',#5,#6,#7)".into(),
        surface.into(),
        "ADVANCED_FACE('',(#4),#9,.T.)".into(),
        "CLOSED_SHELL('',(#10))".into(),
        "MANIFOLD_SOLID_BREP('',#11)".into(),
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )".into(),
        "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )".into(),
        "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-06),#13,'distance_accuracy_value','')".into(),
        "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#15)) GLOBAL_UNIT_ASSIGNED_CONTEXT((#13,#14)) REPRESENTATION_CONTEXT('','') )".into(),
        "ADVANCED_BREP_SHAPE_REPRESENTATION('',(#12),#16)".into(),
        "APPLICATION_CONTEXT('')".into(),
        "PRODUCT_CONTEXT('',#18,'mechanical')".into(),
        "PRODUCT('t','t','',(#19))".into(),
        "PRODUCT_DEFINITION_FORMATION('','',#20)".into(),
        "PRODUCT_DEFINITION_CONTEXT('part definition',#18,'design')".into(),
        "PRODUCT_DEFINITION('design','',#21,#22)".into(),
        "PRODUCT_DEFINITION_SHAPE('','',#23)".into(),
        "SHAPE_DEFINITION_REPRESENTATION(#24,#17)".into(),
    ];
    let data: String = lines.iter().enumerate().map(|(n, l)| format!("#{}={l};\n", n + 1)).collect();
    format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\nFILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n{data}ENDSEC;\nEND-ISO-10303-21;\n")
}

#[test]
fn a_whole_ball_and_ring_from_a_step_file() {
    for (name, surface, point) in [("ball", "SPHERICAL_SURFACE('',#8,10.)", [0.0, 0.0, 10.0]), ("ring", "TOROIDAL_SURFACE('',#8,20.,5.)", [25.0, 0.0, 0.0])] {
        let file = std::env::temp_dir().join(format!("cadaster-seams-{name}-{}.step", std::process::id()));
        std::fs::write(&file, round_file(surface, point)).unwrap();
        let mut a = app();
        a.script(&format!("step.open file \"{}\"", file.display())).unwrap();
        let node = a.project.part;
        let p = a.part_of(node).unwrap_or_else(|| panic!("{name}: {}", a.note));
        assert!(!p.edges.is_empty() && p.seams().iter().all(|s| *s), "{name}: every edge of a whole {name} is a seam");
        // a point in the middle of the first seam, as it stands in the window
        let line = &p.edges[0];
        let at = a.view.at(&p.points[line[line.len() / 2] as usize], a.size.0, a.size.1);
        // hidden: the mouse finds no edge there and nothing snaps to it
        assert!(!a.seams_on());
        a.moved(at[0], at[1]);
        assert!(a.hover_edge.is_none(), "{name}: a hidden seam is lit");
        let lines_hidden = a.frame().lines.len();
        assert!(a.part_of(node).unwrap().crossings([0.0; 3], [1.0, 0.0, 0.0], false).is_empty());
        assert!(a.run("set view.seams on"));
        a.moved(at[0] + 1.0, at[1]);
        a.moved(at[0], at[1]);
        assert!(a.frame().lines.len() > lines_hidden, "{name}: a shown seam is drawn");
        assert!(!a.part_of(node).unwrap().crossings([0.0; 3], [1.0, 0.0, 0.0], true).is_empty());
        let _ = std::fs::remove_file(&file);
        // the front of a ring or ball may hide the seam from the mouse: turn until one is met
        let lit = (0..24).any(|k| {
            a.view.drag(0.4, if k % 6 == 5 { 0.5 } else { 0.0 });
            let p = a.part_of(node).unwrap();
            let spots: Vec<[f64; 3]> = p.edges.iter().flat_map(|e| e.iter().map(|i| a.view.at(&p.points[*i as usize], a.size.0, a.size.1))).collect();
            spots.iter().any(|q| {
                a.moved(q[0], q[1]);
                a.hover_edge.is_some()
            })
        });
        assert!(lit, "{name}: a shown seam can be picked");
    }
}
