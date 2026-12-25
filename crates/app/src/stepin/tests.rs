// opening STEP files, tested on texts written here (a cube by hand, bodies of our own kernel) and,
// when CADASTER_STEP_CORPUS names a folder, on every file of it
use super::*;
use crate::app::App;
use crate::project::Kind;
use crate::settings::Settings;

// ---------------------------------------------------------------- texts

/// a small writer of STEP lines
#[derive(Default)]
struct T {
    s: String,
    n: u64,
}

impl T {
    fn add(&mut self, e: &str) -> u64 {
        self.n += 10;
        self.s += &format!("#{}={e};\n", self.n);
        self.n
    }
    fn pt(&mut self, p: V3) -> u64 {
        self.add(&format!("CARTESIAN_POINT('',({:?},{:?},{:?}))", p[0], p[1], p[2]))
    }
    fn dir(&mut self, d: V3) -> u64 {
        self.add(&format!("DIRECTION('',({:?},{:?},{:?}))", d[0], d[1], d[2]))
    }
    fn frame(&mut self, o: V3, z: V3, x: V3) -> u64 {
        let (a, b, c) = (self.pt(o), self.dir(z), self.dir(x));
        self.add(&format!("AXIS2_PLACEMENT_3D('',#{a},#{b},#{c})"))
    }
    /// the colour of a solid or of a face
    fn colour(&mut self, item: u64, c: V3) {
        let rgb = self.add(&format!("COLOUR_RGB('',{:?},{:?},{:?})", c[0], c[1], c[2]));
        let a = self.add(&format!("FILL_AREA_STYLE_COLOUR('',#{rgb})"));
        let b = self.add(&format!("FILL_AREA_STYLE('',(#{a}))"));
        let c = self.add(&format!("SURFACE_STYLE_FILL_AREA(#{b})"));
        let d = self.add(&format!("SURFACE_SIDE_STYLE('',(#{c}))"));
        let e = self.add(&format!("SURFACE_STYLE_USAGE(.BOTH.,#{d})"));
        let f = self.add(&format!("PRESENTATION_STYLE_ASSIGNMENT((#{e}))"));
        self.add(&format!("STYLED_ITEM('',(#{f}),#{item})"));
    }
    /// a cube with its corner at o: its solid and its six faces (bottom, top, front, back, left,
    /// right)
    fn cube(&mut self, name: &str, o: V3, s: f64) -> (u64, Vec<u64>) {
        const FACES: [([usize; 4], V3); 6] = [
            ([0, 2, 3, 1], [0.0, 0.0, -1.0]),
            ([4, 5, 7, 6], [0.0, 0.0, 1.0]),
            ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
            ([2, 6, 7, 3], [0.0, 1.0, 0.0]),
            ([0, 4, 6, 2], [-1.0, 0.0, 0.0]),
            ([1, 3, 7, 5], [1.0, 0.0, 0.0]),
        ];
        let at = |k: usize| [0, 1, 2].map(|i| o[i] + s * (k >> i & 1) as f64);
        let corners: Vec<u64> = (0..8).map(|k| {
            let p = self.pt(at(k));
            self.add(&format!("VERTEX_POINT('',#{p})"))
        }).collect();
        let mut edges: HashMap<(usize, usize), u64> = HashMap::new();
        let mut faces = vec![];
        for (ring, n) in FACES {
            let mut used = vec![];
            for k in 0..4 {
                let (a, b) = (ring[k], ring[(k + 1) % 4]);
                let key = (a.min(b), a.max(b));
                if !edges.contains_key(&key) {
                    let (p, q) = (at(key.0), at(key.1));
                    let (o, d) = (self.pt(p), self.dir([q[0] - p[0], q[1] - p[1], q[2] - p[2]]));
                    let v = self.add(&format!("VECTOR('',#{d},{s:?})"));
                    let l = self.add(&format!("LINE('',#{o},#{v})"));
                    let e = self.add(&format!("EDGE_CURVE('',#{},#{},#{l},.T.)", corners[key.0], corners[key.1]));
                    edges.insert(key, e);
                }
                used.push(self.add(&format!("ORIENTED_EDGE('',*,*,#{},{})", edges[&key], if a < b { ".T." } else { ".F." })));
            }
            let list: Vec<String> = used.iter().map(|e| format!("#{e}")).collect();
            let l = self.add(&format!("EDGE_LOOP('',({}))", list.join(",")));
            let b = self.add(&format!("FACE_OUTER_BOUND('',#{l},.T.)"));
            let f = self.frame(at(ring[0]), n, if n[0].abs() > 0.5 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] });
            let p = self.add(&format!("PLANE('',#{f})"));
            faces.push(self.add(&format!("ADVANCED_FACE('',(#{b}),#{p},.T.)")));
        }
        let list: Vec<String> = faces.iter().map(|f| format!("#{f}")).collect();
        let shell = self.add(&format!("CLOSED_SHELL('',({}))", list.join(",")));
        (self.add(&format!("MANIFOLD_SOLID_BREP('{name}',#{shell})")), faces)
    }
    fn context(&mut self) -> u64 {
        let l = self.add("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.MILLI.,.METRE.) )");
        let a = self.add("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($,.RADIAN.) )");
        let s = self.add("( NAMED_UNIT(*) SI_UNIT($,.STERADIAN.) SOLID_ANGLE_UNIT() )");
        let u = self.add(&format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(1.E-06),#{l},'distance_accuracy_value','')"));
        self.add(&format!("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{u})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{l},#{a},#{s})) REPRESENTATION_CONTEXT('',''))"))
    }
    /// a product with this shape representation; gives its definition
    fn product(&mut self, name: &str, rep: u64) -> u64 {
        let ac = self.add("APPLICATION_CONTEXT('')");
        let pc = self.add(&format!("PRODUCT_CONTEXT('',#{ac},'mechanical')"));
        let p = self.add(&format!("PRODUCT('{name}','{name}','',(#{pc}))"));
        let f = self.add(&format!("PRODUCT_DEFINITION_FORMATION('','',#{p})"));
        let dc = self.add(&format!("PRODUCT_DEFINITION_CONTEXT('part definition',#{ac},'design')"));
        let d = self.add(&format!("PRODUCT_DEFINITION('design','',#{f},#{dc})"));
        let s = self.add(&format!("PRODUCT_DEFINITION_SHAPE('','',#{d})"));
        self.add(&format!("SHAPE_DEFINITION_REPRESENTATION(#{s},#{rep})"));
        d
    }
    fn done(self) -> String {
        format!("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('test'),'2;1');\nFILE_NAME('t','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\nENDSEC;\nDATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n", self.s)
    }
}

/// a 10 mm cube, the solid grey-blue, its top face red; and the number of that face
fn cube_text() -> (String, u64) {
    let mut t = T::default();
    let (solid, faces) = t.cube("Body", [0.0; 3], 10.0);
    t.colour(solid, [0.2, 0.4, 0.6]);
    t.colour(faces[1], [1.0, 0.0, 0.0]);
    let c = t.context();
    let o = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let r = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{o},#{solid}),#{c})"));
    t.product("cube", r);
    (t.done(), faces[1])
}

/// an assembly "rig": the product "Fu\X\DFe" (Fusse in German letters) used twice, moved and
/// turned, and a product with two solids
fn rig_text() -> String {
    let mut t = T::default();
    let (foot, _) = t.cube("", [0.0; 3], 1.0);
    let (a, _) = t.cube("left", [0.0; 3], 2.0);
    let (b, _) = t.cube("right", [5.0, 0.0, 0.0], 3.0);
    let c = t.context();
    let o = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let foot_rep = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{o},#{foot}),#{c})"));
    let foot_pd = t.product("Fu\\X\\DFe", foot_rep);
    let pair_rep = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{o},#{a},#{b}),#{c})"));
    let pair_pd = t.product("pair", pair_rep);
    let p1 = t.frame([10.0, 0.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let p2 = t.frame([0.0, 20.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]);
    let p3 = t.frame([0.0, 0.0, 30.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let rep = t.add(&format!("SHAPE_REPRESENTATION('',(#{o},#{p1},#{p2},#{p3}),#{c})"));
    let pd = t.product("rig", rep);
    for (k, (place, child, child_pd)) in [(p1, foot_rep, foot_pd), (p2, foot_rep, foot_pd), (p3, pair_rep, pair_pd)].iter().enumerate() {
        let i = t.add(&format!("ITEM_DEFINED_TRANSFORMATION('','',#{o},#{place})"));
        let r = t.add(&format!("( REPRESENTATION_RELATIONSHIP('','',#{child},#{rep}) REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#{i}) SHAPE_REPRESENTATION_RELATIONSHIP() )"));
        let n = t.add(&format!("NEXT_ASSEMBLY_USAGE_OCCURRENCE('{k}','use {k}','',#{pd},#{child_pd},$)"));
        let s = t.add(&format!("PRODUCT_DEFINITION_SHAPE('','',#{n})"));
        t.add(&format!("CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#{r},#{s})"));
    }
    t.done()
}

/// a plate 60 x 40 x 10 with a round hole of radius 5 in its middle, by our own kernel
fn plate_text() -> String {
    let o = kernel::Outline::Path(vec![[0.0, 0.0], [60.0, 0.0], [60.0, 40.0], [0.0, 40.0]]);
    let hole = kernel::Outline::Circle { center: [30.0, 20.0], radius: 5.0 };
    kernel::write_step(&[kernel::prism(&o, &[hole], 10.0).unwrap()], "plate", 1e-6)
}

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("cadaster-step-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// writes the text and gives the command that opens it
fn file(dir: &std::path::Path, name: &str, text: &str) -> String {
    std::fs::write(dir.join(name), text).unwrap();
    format!("step.open file \"{}\"", dir.join(name).display())
}

fn app() -> App {
    let mut a = App::new(Settings::defaults());
    a.corner_y();
    a.sized(1000, 700);
    a
}

fn names(a: &App) -> Vec<String> {
    a.project.rows().iter().map(|(d, i)| format!("{}{}", "  ".repeat(*d), a.project.nodes[*i].name)).collect()
}

fn doc<'a>(a: &'a App, name: &str) -> &'a crate::doc::Doc {
    match a.project.find(name).map(|i| &a.project.nodes[i].kind) {
        Ok(Kind::Part(d)) => d,
        _ => panic!("no part {name}"),
    }
}

fn body<'a>(a: &'a App, name: &str) -> &'a Part {
    doc(a, name).part.as_ref().unwrap()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * (1.0 + b.abs())
}

/// everything of the project that a refused command must leave as it was
fn state(a: &App) -> String {
    let bodies: Vec<String> = a.project.placed.iter().flatten().map(|p| format!("{:?}{:?}{:?}", p.volume, p.solid, p.points)).collect();
    format!("{}\n{}\n{:?}", a.project.list(), a.project.recipe().join("\n"), bodies)
}

// ---------------------------------------------------------------- one file

#[test]
fn a_cube_opens_as_one_part_with_its_colours_ids_and_measures() {
    let d = folder("cube");
    let (text, red) = cube_text();
    let mut a = app();
    assert!(a.run(&file(&d, "my cube.step", &text)), "{}", a.note);
    assert!(a.note.contains("1 part, 6 faces; volume 1000.000 mm3, area 600.000 mm2"), "{}", a.note);
    assert_eq!(names(&a), ["my cube.1"]);
    let b = body(&a, "my cube");
    assert!(near(b.volume, 1000.0) && b.triangles.len() == 12 && b.edges.len() == 12);
    assert_eq!(doc(&a, "my cube").sketches().0, ["STEP: my cube.step, 6 faces"]);
    assert_eq!(doc(&a, "my cube").history(), ["STEP: my cube.step, 6 faces"]);
    // the colours: the solid, and its top face
    let i = a.project.part;
    assert_eq!(a.project.nodes[i].name, "my cube.1");
    assert_eq!(a.color_of(i), 0x336699);
    let read = b.read.as_ref().unwrap();
    assert_eq!(read.paint, [None, Some(0xff0000), None, None, None, None]);
    assert_eq!(face_words(b, 1).unwrap(), format!("face #{red} (flat)"));
    // the log names the copy, not the file
    let line = a.project.recipe().last().unwrap().clone();
    assert_eq!(line, format!("step.open file \"imports/{:016x}-my cube.step\" as part name \"my cube.1\" exact_name", checksum(text.as_bytes())));
    // the drawn picture holds the red of the face, and a colour of the person wins over it
    // (without the green layer of the active part, which would mix into the red)
    a.set.put_quiet("view.active_outline", "off");
    let red_in = |a: &App| a.frame().solid.chunks(6).any(|c| c[3] > 0.3 && c[4] == 0.0 && c[5] == 0.0);
    assert!(red_in(&a));
    assert!(a.run("color hex #00ff00 row \"my cube\"") && !red_in(&a));
    assert!(a.run("color off row \"my cube\"") && red_in(&a));
    std::fs::remove_dir_all(d).unwrap();
}

#[test]
fn undo_takes_the_import_back_and_the_same_file_opens_twice() {
    let d = folder("twice");
    let mut a = app();
    let before = state(&a);
    let cmd = file(&d, "cube.step", &cube_text().0);
    assert!(a.run(&cmd) && a.run(&cmd), "{}", a.note);
    {
        let mut all = names(&a);
        all.sort();
        assert_eq!(all, ["cube.1", "cube.2"]);
    }
    assert!(a.run("undo") && a.run("undo"));
    assert_eq!(state(&a), before);
}

#[test]
fn an_assembly_keeps_its_tree_and_shares_its_parts() {
    let d = folder("rig");
    let mut a = app();
    assert!(a.run(&file(&d, "rig.stp", &rig_text())), "{}", a.note);
    assert!(a.note.contains("3 parts used 4 times, 18 faces, 6 rows"), "{}", a.note);
    assert_eq!(names(&a), ["rig.1", "  Fusse", "  Fusse.1", "  pair", "    left", "    right"]);
    let at = |n: &str| a.project.nodes.iter().position(|x| x.name == n).unwrap();
    assert!(matches!(a.project.nodes[at("Fusse.1")].kind, Kind::Instance(s) if s == at("Fusse")));
    let span = |n: &str| {
        let p = &a.project.placed[at(n)].as_ref().unwrap().points;
        [0, 1, 2].map(|i| [p.iter().map(|q| q[i]).fold(f64::MAX, f64::min), p.iter().map(|q| q[i]).fold(f64::MIN, f64::max)])
    };
    assert_eq!(span("Fusse"), [[10.0, 11.0], [0.0, 1.0], [0.0, 1.0]]);
    assert_eq!(span("Fusse.1"), [[-1.0, 0.0], [20.0, 21.0], [0.0, 1.0]]);
    assert_eq!(span("right"), [[5.0, 8.0], [0.0, 3.0], [30.0, 33.0]]);
    // written and read back: the same solids at the same places
    let text = crate::stepasm::write(&a.project, &a.lib, &a.set, None, "all", &ID).unwrap();
    let back = kernel::read_step_tree(text.as_bytes()).unwrap();
    assert_eq!((back.parts.len(), back.flatten().len()), (3, 4));
    assert!(near(back.flatten().iter().map(|u| back.parts[u.0].volume).sum(), 1.0 + 1.0 + 8.0 + 27.0));
    // the text of our own assembly opens too, as part refuses it
    let cmd = file(&d, "again.step", &text);
    assert!(!a.run(&format!("{cmd} as part")) && a.note.contains("holds 3 solids: it opens as an assembly"), "{}", a.note);
    assert!(a.run(&format!("{cmd} name \"Second rig\"")), "{}", a.note);
    assert!(names(&a).contains(&String::from("Second rig.1")));
}

#[test]
fn several_solids_without_a_structure_and_a_single_one_as_an_assembly() {
    let d = folder("many");
    let mut t = T::default();
    let (x, y) = (t.cube("", [0.0; 3], 1.0).0, t.cube("", [4.0, 0.0, 0.0], 1.0).0);
    let c = t.context();
    let o = t.frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let r = t.add(&format!("ADVANCED_BREP_SHAPE_REPRESENTATION('',(#{o},#{x},#{y}),#{c})"));
    t.product("two", r);
    let mut a = app();
    assert!(a.run(&file(&d, "two.step", &t.done())), "{}", a.note);
    assert_eq!(names(&a), ["two.1", "  Part", "  Part.1"]);
    assert!(a.run(&format!("{} as assembly name One", file(&d, "cube.step", &cube_text().0))), "{}", a.note);
    assert_eq!(names(&a)[..2], ["One.1", "  Body"]);
}

// ---------------------------------------------------------------- the copy

#[test]
fn a_project_uses_its_own_copy_and_a_missing_one_stops_only_that_step() {
    let d = folder("copy");
    let cmd = file(&d, "plate.step", &plate_text());
    let open = |lines: &str| {
        let mut p = crate::project::Project::new();
        p.imports.dir = Some(d.clone());
        p.replaying = true;
        for l in lines.lines() {
            p.run(l).unwrap_or_else(|e| panic!("{l}: {e}"));
        }
        p.replaying = false;
        p
    };
    let mut p = crate::project::Project::new();
    (p.imports.dir, p.imports.write) = (Some(d.clone()), true);
    p.run(&cmd).unwrap();
    p.run("copy row plate").unwrap();
    p.run("place row plate.2 dx 100").unwrap();
    p.run("part name Mine").unwrap();
    p.run("rect from 0 0 to 5 5").unwrap();
    p.run("extrude height 5").unwrap();
    let log = p.recipe().join("\n");
    let copy = d.join(format!("imports/{:016x}-plate.step", checksum(plate_text().as_bytes())));
    assert!(copy.is_file());
    // the file the person opened changes and goes: nothing happens to the project
    std::fs::write(d.join("plate.step"), "something else").unwrap();
    assert_eq!(open(&log).list(), p.list());
    std::fs::remove_file(d.join("plate.step")).unwrap();
    assert_eq!(open(&log).list(), p.list());
    // the copy is changed, then gone: the row says so, the rest of the project is there, and the
    // log is kept whole
    let good = std::fs::read(&copy).unwrap();
    for bad in [Some("x"), None] {
        match bad {
            Some(t) => std::fs::write(&copy, t).unwrap(),
            None => std::fs::remove_file(&copy).unwrap(),
        }
        let mut q = open(&log);
        let list = q.list();
        assert!(list.contains(if bad.is_some() { "was changed since it was opened" } else { "is missing" }), "{list}");
        assert!(list.contains("\"Mine.1\": part, 125.000 mm3") && list.contains("\"plate.1\": part, no body"), "{list}");
        assert!(q.trouble().iter().any(|t| t.contains("put the file back")), "{:?}", q.trouble());
        assert_eq!(q.recipe().join("\n"), log);
        // undo works with the copy gone, and a typed command does not hide its failure
        q.run("undo").unwrap();
        assert!(q.run("hide row nothing").is_err());
    }
    // the copy is back: everything is as it was
    std::fs::write(&copy, good).unwrap();
    assert_eq!(open(&log).list(), p.list());
    // typed, a missing file is a plain refusal
    let before = p.list();
    assert!(p.run("step.open file nowhere.step").unwrap_err().contains("there is no file nowhere.step"));
    assert!(p.run("step.open file imports/0123456789abcdef-gone.step").unwrap_err().contains("is missing"));
    assert_eq!(p.list(), before);
    std::fs::remove_dir_all(d).unwrap();
}

// ---------------------------------------------------------------- refusals

#[test]
fn a_refused_file_says_what_and_how_many_and_changes_nothing() {
    let d = folder("refused");
    let text = cube_text().0;
    // two planes become other surfaces
    let turned = |kinds: &[&str]| {
        let mut out = text.clone();
        for k in kinds {
            let at = out.find("PLANE('',").unwrap();
            let end = at + out[at..].find(')').unwrap();
            out.replace_range(at..end, &format!("{k}('',{}", &out[at + 9..end].to_string()));
            out = out.replacen(&format!("{k}('',"), &format!("{k}( '',"), 1);
        }
        out
    };
    let mut a = app();
    let before = state(&a);
    let mut said = |name: &str, text: &str| {
        assert!(!a.run(&file(&d, name, text)));
        assert_eq!(state(&a), before);
        a.note.clone()
    };
    // (sphere and torus are read since kernel stage 6, so the example is a free-form face)
    assert_eq!(said("t.step", &turned(&["BEZIER_SURFACE", "BEZIER_SURFACE"])).split(" are not").next().unwrap().split_once(": ").unwrap().1, "BEZIER_SURFACE: 2 faces: free-form faces");
    let two = said("s.step", &turned(&["OFFSET_SURFACE", "RECTANGULAR_TRIMMED_SURFACE"]));
    assert!(two.contains("OFFSET_SURFACE: 1 face: ") && two.contains("; RECTANGULAR_TRIMMED_SURFACE: 1 face: ") && !two.contains('\n'), "{two}");
    assert!(said("odd.step", &turned(&["SOME_NEW_THING"])).contains("SOME_NEW_THING: 1 time: the program does not know this kind"));
    assert!(said("no.step", "hello").contains("is not a STEP file, or a damaged one"));
    let empty = T::default().done();
    assert!(said("empty.step", &empty).contains("holds no solid body"));
    assert!(said("cut.step", &text[..text.len() / 2]).contains("cut.step is not opened"));
    // the words of the command
    for (cmd, what) in [("step.open", "file is missing"), ("step.open x.step", "is not a name"), ("step.open file x.step as sheet", "part or assembly"), ("step.open file x.step colour red", "there is no file x.step colour red")] {
        assert!(!a.run(cmd) && a.note.contains(what), "{cmd}: {}", a.note);
    }
}

#[test]
fn every_kind_has_plain_words() {
    let r = |t: &str| refusal_words(&StepRefusal { entity: Some(7), kind: String::from("TOROIDAL_SURFACE"), text: t.to_string() });
    assert_eq!(r("not supported yet (x); unsupported in the solids: TOROIDAL_SURFACE x12"), "TOROIDAL_SURFACE: 12 faces: rounded edges are not read yet");
    assert_eq!(r("not supported yet (x); unsupported in the solids: B_SPLINE_SURFACE_WITH_KNOTS+RATIONAL_B_SPLINE_SURFACE x1, SPHERICAL_SURFACE x3"), "B_SPLINE_SURFACE_WITH_KNOTS: 1 face: free-form faces are not read yet; SPHERICAL_SURFACE: 3 faces: ball faces and rounded corners are not read yet");
    // any other refusal keeps the words of the kernel and the number in the file
    assert_eq!(r("is a direction of length zero"), "#7 TOROIDAL_SURFACE is a direction of length zero");
    assert_eq!(ascii("L\u{fc}ftd\u{fc}se \u{43a}; \"1\""), "Lueftduese _, '1'");
    assert_eq!((stem("a.b.STEP"), stem("x.stp"), stem(".stp")), ("a.b", "x", ".stp"));
}

// ---------------------------------------------------------------- the row commands

#[test]
fn the_row_commands_work_on_a_read_part() {
    let d = folder("rows");
    let mut a = app();
    let v = 60.0 * 40.0 * 10.0 - std::f64::consts::PI * 25.0 * 10.0;
    assert!(a.run(&file(&d, "plate.step", &plate_text())), "{}", a.note);
    for cmd in ["select row plate", "hide", "show", "rename to Plate", "copy", "instance", "place dx 100 row Plate.2", "turn axis x angle 90 row Plate.2", "lay plane xz row Plate.2", "mirror plane yz row Plate.2", "color hex #c04020 row Plate.2", "assembly name Box", "move row Plate.2 to Box", "delete row Plate.1.1"] {
        assert!(a.run(cmd), "{cmd}: {}", a.note);
    }
    let v_of = |a: &App, n: &str| body(a, n).volume;
    assert!((v_of(&a, "Plate.1") - v).abs() < 1e-6 && (v_of(&a, "Plate.2") - v).abs() < 1e-6);
    // a mirrored part keeps the numbers of its faces and their form
    let (was, now) = (body(&a, "Plate.1"), body(&a, "Plate.2"));
    for i in 0..was.faces {
        assert_eq!(face_words(was, i), face_words(now, i));
        assert!(face_words(was, i).unwrap().contains('#'));
    }
    // step of one part alone: the exact body, under the name of the row
    let to = d.join("one.step");
    a.script(&format!("step file {} row Plate.1; stl file {} row Plate.1", to.display(), d.join("one.stl").display())).unwrap();
    let back = kernel::read_step(&std::fs::read(&to).unwrap()).unwrap();
    assert!((back.solids[0].body.volume_checked().unwrap() - v).abs() < 1e-9 * v);
    assert!(String::from_utf8(std::fs::read(&to).unwrap()).unwrap().contains("PRODUCT('Plate.1'"));
    assert!(std::fs::metadata(d.join("one.stl")).unwrap().len() > 84 + 50 * 12);
    // the whole project: both, the mirrored one too
    let text = crate::stepasm::write(&a.project, &a.lib, &a.set, None, "all", &ID).unwrap();
    let back = kernel::read_step(text.as_bytes()).unwrap();
    assert_eq!(back.solids.len(), 2);
    assert!(back.solids.iter().all(|s| (s.body.volume_checked().unwrap() - v).abs() < 1e-8 * v));
    // one undo takes one step back, over the import too
    for _ in 0..13 {
        assert!(a.run("undo"), "{}", a.note);
    }
    assert_eq!(names(&a), ["plate.1"]);
}

#[test]
fn a_sketch_on_a_face_changes_the_body_or_is_refused_and_then_nothing_changed() {
    let d = folder("change");
    let mut a = app();
    assert!(a.run(&file(&d, "plate.step", &plate_text())));
    let v = body(&a, "plate").volume;
    // on the top: a pocket and a boss; on a side: the body is turned for the kernel
    let ok = |a: &mut App, lines: &[&str]| lines.iter().for_each(|l| assert!(a.run(l), "{l}: {}", a.note));
    ok(&mut a, &["sketch cut origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1", "rect from 5 5 to 15 15", "extrude height 4 cut"]);
    assert!((body(&a, "plate").volume - (v - 400.0)).abs() < 1e-6);
    ok(&mut a, &["sketch add origin 0 0 0 x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0", "circle at 45 5 radius 3", "extrude height 6 add"]);
    let v2 = v - 400.0 + std::f64::consts::PI * 9.0 * 6.0;
    assert!((body(&a, "plate").volume - v2).abs() < 1e-6, "{}", body(&a, "plate").volume);
    // the faces that were not touched still know their number, the new ones have none
    let b = body(&a, "plate");
    let known = b.read.as_ref().unwrap().faces.iter().filter(|f| f.is_some()).count();
    assert!(known >= 7 && known < b.faces, "{known} of {}", b.faces);
    assert_eq!(doc(&a, "plate").sketches().0.len(), 3);
    // refused, each for its reason, and the part is as it was
    let tries: &[(&[&str], &str)] = &[
        // into the hole
        (&["sketch cut origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1", "rect from 20 15 to 40 25"], "extrude height 2 cut"),
        // out of the other side
        (&["sketch cut origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1", "rect from 45 5 to 50 10"], "extrude height 12 cut"),
        // sideways into the wall of the hole
        (&["sketch cut origin 0 0 0 x_axis 1 0 0 y_axis 0 0 1 normal 0 -1 0", "rect from 25 2 to 35 8"], "extrude height 18 cut"),
        // in the air
        (&["sketch add origin 0 0 20 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1", "rect from 45 5 to 50 10"], "extrude height 2 add"),
        (&["sketch cut origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1", "circle at 30 20 radius 12"], "conecut angle 30"),
    ];
    for (lines, last) in tries {
        ok(&mut a, lines);
        let before = state(&a);
        assert!(!a.run(last), "{last}: {}", a.note);
        assert!(a.note.starts_with("! "), "{}", a.note);
        assert_eq!(state(&a), before, "{last}");
        lines.iter().for_each(|_| assert!(a.run("undo")));
    }
    // no sketch is open on a freshly read part
    assert!(a.run(&file(&d, "cube.step", &cube_text().0)));
    let before = state(&a);
    for cmd in ["extrude height 5", "revolve", "sheet.plate thickness 2", "edit sketch 1", "clear"] {
        assert!(!a.run(cmd) && a.note.contains(if cmd == "clear" { "no sketch is open" } else { "STEP" }), "{cmd}: {}", a.note);
        assert_eq!(state(&a), before, "{cmd}");
    }
    // drawing starts a sketch of its own, and what is pulled from it is a part of its own
    ok(&mut a, &["rect from 0 0 to 5 5", "extrude height 5"]);
    assert!(near(body(&a, "cube").volume, 1000.0) && near(body(&a, "Part").volume, 125.0));
}

#[test]
fn cut_and_fuse_with_a_read_part_check_or_leave_everything() {
    let d = folder("combine");
    let mut a = app();
    assert!(a.run("set model.keep_tool on"));
    for l in [file(&d, "cube.step", &cube_text().0).as_str(), "part name Pin", "rect from 6 6 to 14 14", "extrude height 20"] {
        assert!(a.run(l), "{l}: {}", a.note);
    }
    // the read part is cut by one of ours, then one of ours by the read part
    assert!(a.run("cut row cube by Pin"), "{}", a.note);
    assert!(near(body(&a, "cube").volume, 1000.0 - 160.0));
    assert!(a.run("undo") && a.run("cut row Pin by cube"), "{}", a.note);
    assert!(near(body(&a, "Pin").volume, 1280.0 - 160.0));
    assert!(body(&a, "Pin").read.is_some());
    // written and read back
    // (the cube that cuts is not hidden by the program: it is written too, until it is hidden)
    let volumes = |a: &App| -> Vec<f64> {
        let text = crate::stepasm::write(&a.project, &a.lib, &a.set, None, "all", &ID).unwrap();
        kernel::read_step(text.as_bytes()).unwrap().solids.iter().map(|s| s.body.volume_checked().unwrap()).collect()
    };
    let both = volumes(&a);
    assert!(both.len() == 2 && near(both.iter().sum(), 2120.0), "{both:?}");
    assert!(a.run("hide row cube"));
    assert!(matches!(volumes(&a)[..], [v] if near(v, 1120.0)));
    assert!(a.run("undo"));
    assert!(a.run("undo") && a.run("fuse row cube with Pin"), "{}", a.note);
    assert!(near(body(&a, "cube").volume, 1000.0 + 1280.0 - 160.0));
    assert!(a.run("combine row cube") && near(body(&a, "cube").volume, 1000.0));
    // bodies that do not meet
    assert!(a.run("place row Pin dx 100"));
    let before = state(&a);
    assert!(!a.run("common row cube with Pin"));
    assert_eq!(state(&a), before);
}

#[test]
fn a_bolt_drills_a_read_part_also_over_another_hole() {
    let d = folder("bolt");
    let mut a = app();
    let v = 60.0 * 40.0 * 10.0 - std::f64::consts::PI * 25.0 * 10.0;
    assert!(a.run(&file(&d, "plate.step", &plate_text())));
    // the shank runs along +Z from under the head
    assert!(a.run("fasteners.bolt size M6 length 30") && a.run("place dx 12 dy 12 dz -5 row \"Bolt M6x30.1\""), "{}", a.note);
    let p = body(&a, "plate");
    let r = doc(&a, "Bolt M6x30.1").negative.unwrap().dia / 2.0;
    assert_eq!((p.holes, p.not_cut.clone()), (1, None));
    assert!((p.volume - (v - std::f64::consts::PI * r * r * 10.0)).abs() < 1e-6);
    // over the wall of the hole of the plate: the two holes run into each other (0.0.71)
    assert!(a.run("place dx 14 dy 8 row \"Bolt M6x30.1\""));
    let p = body(&a, "plate");
    // the lens two circles share: 5 mm (the hole at 30 20) and r, 4 mm apart
    let (big, off) = (5.0f64, 4.0f64);
    let (u, w) = ((off * off + r * r - big * big) / (2.0 * off), (off * off + big * big - r * r) / (2.0 * off));
    let lens = r * r * (u / r).acos() - u * (r * r - u * u).sqrt() + big * big * (w / big).acos() - w * (big * big - w * w).sqrt();
    assert_eq!((p.holes, p.not_cut.clone()), (1, None), "{}", a.note);
    assert!((p.volume - (v - (std::f64::consts::PI * r * r - lens) * 10.0)).abs() < 1e-5, "{}", p.volume);
}

// ---------------------------------------------------------------- the window

#[test]
fn faces_and_edges_light_up_and_are_named_and_measured() {
    let d = folder("hover");
    let mut a = app();
    let (text, red) = cube_text();
    assert!(a.run(&file(&d, "cube.step", &text)));
    a.key('f');
    // straight onto the top face
    let at = |a: &App, p: V3| a.view.at(&p, a.size.0, a.size.1);
    let q = at(&a, [5.0, 5.0, 10.0]);
    a.moved(q[0], q[1]);
    assert_eq!(a.step_words().unwrap(), format!("face #{red} (flat) of cube.1"));
    a.press(q[0], q[1], "left");
    a.release("left");
    assert!(a.note.contains(&format!("selected: face #{red} (flat) of cube.1; volume 1000.000 mm3, area 600.000 mm2")), "{}", a.note);
    // an edge at the back does not take the mouse from the face in front of it
    a.corner_y();
    let q = at(&a, [0.0, 2.0, 0.0]);
    a.moved(q[0], q[1]);
    assert!(a.hover_edge.is_none() && a.step_words().unwrap().starts_with("face #"), "{:?}", a.step_words());
    a.key('f');
    // its edge, and the measure from there to the face at the other side
    let q = at(&a, [10.0, 5.0, 10.0]);
    a.moved(q[0], q[1]);
    let words = a.step_words().unwrap();
    assert!(words.starts_with("edge #") && words.ends_with("(line), 10 mm of cube.1"), "{words}");
    a.key('m');
    a.press(q[0], q[1], "left");
    a.release("left");
    a.corner_y();
    let q = at(&a, [5.0, 10.0, 5.0]);
    a.moved(q[0], q[1]);
    a.press(q[0], q[1], "left");
    a.release("left");
    assert!(a.note.contains("distance to the face: 5 mm"), "{}", a.note);
}

#[test]
fn a_body_without_triangles_is_a_dashed_box_with_its_reason() {
    let b = kernel::prism(&kernel::Outline::Circle { center: [1.0, 2.0], radius: 3.0 }, &[], 4.0).unwrap();
    let p = part_of(&b, Err("the reason"), 0.01, &WORLD, None, 1e-6);
    let (lo, hi) = p.points.iter().fold(([f64::MAX; 3], [f64::MIN; 3]), |(l, h), q| ([0, 1, 2].map(|i| q[i].min(l[i])), [0, 1, 2].map(|i| q[i].max(h[i]))));
    assert_eq!((lo, hi), ([-2.0, -1.0, 0.0], [4.0, 5.0, 4.0]));
    assert!(p.triangles.is_empty() && p.edges.len() == 12);
    assert_eq!(edge_words(&p, 11).unwrap(), "only the box of the body is shown: the reason");
    // drawn as dashes: many short lines, no face
    let a = app();
    let mut c = crate::view::Canvas::new(1000, 700, a.look_for_sheet());
    c.part(&p, &a.view, 0xffffff, 0, &[], None, false);
    assert!(c.lines.len() > 12 * 36 * 1 && c.lines.len() % 36 == 0, "{}", c.lines.len());
}

#[test]
fn a_large_file_asks_first_in_the_window_and_not_in_a_script() {
    let d = folder("large");
    let mut a = app();
    let cmd = file(&d, "cube.step", &cube_text().0);
    a.set.put_quiet("import.ask_over_mb", "0.001");
    a.step_path(&d.join("cube.step"));
    let items = a.popup.as_ref().unwrap().items.clone();
    assert!(items[0].starts_with("Open cube.step (") && a.project.recipe().is_empty());
    a.popup_do("step_big", &items[1]);
    assert!(a.project.recipe().is_empty() && a.step_big.is_none());
    a.step_path(&d.join("cube.step"));
    a.popup_do("step_big", &items[0]);
    assert_eq!(a.project.recipe().len(), 1);
    assert!(a.run(&cmd) && a.project.recipe().len() == 2);
    a.step_path(&d.join("cube.txt"));
    assert!(a.note.contains("is not a STEP file"));
}

#[test]
fn a_volume_that_depends_on_how_the_faces_meet_says_so() {
    let mut r = Read { faces: vec![], edges: vec![], paint: vec![], volume: Ok(Measured { value: 1000.0, error: 0.0, closing: 0.6 }), area: Err(String::from("why")), boxed: None, uncertainty: 1e-3 };
    assert_eq!(r.measures(), "volume 1000.000 mm3, the area cannot be measured (why) (the file's faces do not meet exactly: +- 0.600 mm3)");
    r.volume = Ok(Measured { value: 1000.0, error: 0.0, closing: 1e-4 });
    assert!(!r.measures().contains("exactly"));
}

// ---------------------------------------------------------------- the corpus

/// the rows the tree of the kernel must give, counted by itself
fn expected_rows(t: &kernel::StepTree) -> usize {
    fn below(t: &kernel::StepTree, n: usize) -> usize {
        let n = &t.nodes[n];
        n.parts.len() + n.children.iter().map(|&c| if t.nodes[c].children.is_empty() && t.nodes[c].parts.len() == 1 { 1 } else { 1 + below(t, c) }).sum::<usize>()
    }
    match (&t.roots[..], t.flatten().len()) {
        (_, 1) => 1,
        ([one], _) => 1 + below(t, *one),
        (many, _) => 1 + many.iter().map(|&r| if t.nodes[r].children.is_empty() && t.nodes[r].parts.len() == 1 { 1 } else { 1 + below(t, r) }).sum::<usize>(),
    }
}

/// CADASTER_STEP_CORPUS=<folder>: every STEP file of the folder. The class is read from the names
/// of the entities in the text (1 planes, 2 cylinders, 3 cones, 4 ellipse or spline edges, 5
/// sphere or torus, 6 spline surfaces), not asked from the kernel: a file of class 1 to 4 must open
#[test]
fn the_corpus_opens() {
    let Ok(dir) = std::env::var("CADASTER_STEP_CORPUS") else { return };
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir).unwrap().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("step") || e.eq_ignore_ascii_case("stp"))).collect();
    files.sort();
    let mut tried: (usize, std::collections::BTreeMap<String, usize>) = Default::default();
    let (mut per, mut bad, mut slowest, mut worst, mut largest) = ([[0usize; 3]; 7], vec![], (0.0, String::new()), (0.0f64, String::new()), (0, String::new()));
    for f in files {
        let name = f.file_name().unwrap().to_string_lossy().into_owned();
        let bytes = std::fs::read(&f).unwrap();
        let text = String::from_utf8_lossy(&bytes).into_owned();
        let has = |w: &str| text.contains(w);
        let class = match () {
            _ if has("B_SPLINE_SURFACE") => 6,
            _ if has("SPHERICAL_SURFACE") || has("TOROIDAL_SURFACE") => 5,
            _ if has("ELLIPSE") || has("B_SPLINE_CURVE") => 4,
            _ if has("CONICAL_SURFACE") => 3,
            _ if has("CYLINDRICAL_SURFACE") => 2,
            _ => 1,
        };
        per[class][0] += 1;
        let mut a = app();
        let start = std::time::Instant::now();
        let ok = a.run(&format!("step.open file \"{}\"", f.display()));
        let ms = start.elapsed().as_secs_f64() * 1e3;
        if !ok {
            // refused in one line that says something, and the project is as it was
            let clean = a.project.nodes.len() == 2 && a.project.recipe().is_empty() && !a.note.contains('\n') && a.note.contains("is not opened: ");
            if class <= 6 || !clean {
                bad.push(format!("{name} (class {class}): {}", a.note));
            } else {
                per[class][2] += 1;
            }
            continue;
        }
        per[class][1] += 1;
        if ms > slowest.0 {
            slowest = (ms, name.clone());
        }
        if bytes.len() > largest.0 {
            largest = (bytes.len(), format!("{name}: {ms:.0} ms"));
        }
        let mut wrong = |what: String| bad.push(format!("{name} (class {class}): {what}"));
        let tree = kernel::read_step_tree(&bytes).unwrap();
        let rows = a.project.nodes.len() - 2;
        if rows != expected_rows(&tree) {
            wrong(format!("{rows} rows, the kernel's tree has {}", expected_rows(&tree)));
        }
        let uses: Vec<usize> = (2..a.project.nodes.len()).filter(|i| !matches!(a.project.nodes[*i].kind, Kind::Assembly)).collect();
        if uses.len() != tree.flatten().len() {
            wrong(format!("{} uses of parts, the file has {}", uses.len(), tree.flatten().len()));
        }
        for &i in &uses {
            match a.part_of(i) {
                Some(p) if p.read.as_ref().is_some_and(|r| r.boxed.is_some()) => wrong(format!("{} is only a box", a.project.nodes[i].name)),
                Some(p) if p.triangles.is_empty() => wrong(format!("{} has no triangles", a.project.nodes[i].name)),
                Some(_) => {}
                None => wrong(format!("{} has no body", a.project.nodes[i].name)),
            }
        }
        // every triangle comes into the picture
        let count: usize = uses.iter().filter_map(|i| a.part_of(*i)).map(|p| p.triangles.len()).sum();
        if a.frame().solid.len() < count * 18 {
            wrong(String::from("not all of it is drawn"));
        }
        // written and read back
        // the checked value where the body has one; else the measured one (free-form faces whose
        // closing is wider than the checked limit): written and read back it must still be the same
        let sum = |t: &kernel::StepTree| -> Option<f64> { t.flatten().iter().map(|u| { let b = &t.parts[u.0].body; b.volume_checked().ok().or_else(|| b.volume_measured().ok().map(|m| m.value)) }).sum() };
        match crate::stepasm::write(&a.project, &a.lib, &a.set, None, "all", &ID).map(|t| kernel::read_step_tree(t.as_bytes())) {
            Ok(Ok(back)) => match (sum(&tree), sum(&back)) {
                (Some(x), Some(y)) => {
                    let off = (x - y).abs() / x;
                    if off > worst.0 {
                        worst = (off, name.clone());
                    }
                    if off > 1e-9 {
                        wrong(format!("volume {x} is {y} after writing and reading"));
                    }
                }
                _ => wrong(String::from("the volume cannot be measured")),
            },
            Ok(Err(e)) => wrong(format!("written, it is refused: {e}")),
            Err(e) => wrong(format!("not written: {e}")),
        }
        // a small round cut and a stud in the middle of a few flat faces of its first part: made
        // (and then it reads back) or refused, and then the part is as it was
        let node = a.project.part;
        let first = a.part_of(node).unwrap().clone();
        let mut faces: Vec<(u32, usize)> = vec![];
        for (t, f) in first.face_of.iter().enumerate() {
            if faces.last().is_none_or(|l| l.0 != *f) && first.face_plane(t).is_some() {
                faces.push((*f, t));
            }
        }
        // a body whose volume has no checked value (free-form faces) gets no cut tries: the
        // program refuses every change there, which the refusal tests cover
        let tries = if first.solid.volume_checked().is_ok() { 7 } else { 0 };
        for &(_, t) in faces.iter().step_by((faces.len() / 6).max(1)).take(tries) {
            let f = first.face_plane(t).unwrap();
            let nums: Vec<String> = [f.o, f.u, f.v, f.n].iter().flatten().map(|v| format!("{v}")).collect();
            for (word, h) in [("cut", 0.3), ("add", 0.4)] {
                // the assembly may be turned: the plane as the part sees it
                let (turn, shift) = a.project.pose_of(node);
                let inv = crate::project::back(&turn);
                let own: Vec<String> = if turn == ID && shift == [0.0; 3] { nums.clone() } else {
                    let o = crate::project::apply(&inv, [0, 1, 2].map(|i| f.o[i] - shift[i]));
                    [o, crate::project::apply(&inv, f.u), crate::project::apply(&inv, f.v), crate::project::apply(&inv, f.n)].iter().flatten().map(|v| format!("{v}")).collect()
                };
                assert!(a.run(&format!("sketch {word} {}", crate::pairs::frame_text(&own))) && a.run("circle at 0 0 radius 0.2"), "{name}: {}", a.note);
                let before = a.project.list();
                let was = first.solid.volume_checked().unwrap();
                if a.run(&format!("extrude height {h} {word}")) {
                    tried.0 += 1;
                    let p = a.part_of(node).unwrap();
                    let text = p.step_text("x");
                    let v = kernel::read_step(text.as_bytes()).map(|m| m.solids[0].body.volume_checked().unwrap());
                    let want = was + std::f64::consts::PI * 0.04 * if word == "cut" { -h } else { h };
                    if !v.as_ref().is_ok_and(|v| (v - want).abs() < 1e-7 * was) {
                        wrong(format!("{word} on a face: {v:?}, not {want}"));
                    }
                    a.run("undo");
                } else {
                    *tried.1.entry(format!("{word}: {}", a.note.trim_start_matches("! refused: "))).or_default() += 1;
                    if a.project.list() != before {
                        wrong(format!("a refused {word} changed the part"));
                    }
                }
                assert!(a.run("undo") && a.run("undo"));
            }
        }
        // the log alone gives the same project (the file is in the store)
        let (list, last) = (a.project.list(), a.project.recipe().len());
        if !a.run("list") || !a.run("part name Last") || !a.run("undo") || a.project.list() != list || a.project.recipe().len() != last {
            wrong(String::from("undo of a later step changed it"));
        }
    }
    println!("small round cuts and studs on flat faces of read parts: {} made, {} refused: {:?}", tried.0, tried.1.values().sum::<usize>(), tried.1);
    for (c, [all, open, refused]) in per.iter().enumerate().skip(1) {
        println!("class {c}: {all} files, {open} opened, {refused} refused in plain words");
    }
    println!("slowest: {} {:.0} ms; largest that opens: {} KB, {}; worst volume after writing and reading: {:.1e} ({})", slowest.1, slowest.0, largest.0 / 1000, largest.1, worst.0, worst.1);
    bad.iter().for_each(|b| println!("BAD {b}"));
    assert!(bad.is_empty(), "{} problems", bad.len());
}

// ---------------------------------------------------------------- the face map of a changed body

#[test]
fn the_face_map_is_the_one_of_comparing_all_triangles() {
    let path = |p: &[[f64; 2]]| kernel::Outline::Path(p.to_vec());
    let rect = |x: f64, y: f64, w: f64, h: f64| path(&[[x, y], [x + w, y], [x + w, y + h], [x, y + h]]);
    let round = |x: f64, y: f64, radius: f64| kernel::Outline::Circle { center: [x, y], radius };
    let at = |b: &Body, x: f64, y: f64, z: f64| b.face_at([x, y, z]).unwrap();
    let mut pairs: Vec<(&str, Body, Body)> = vec![];
    // a box with holes: one more hole, a pocket
    let holes: Vec<_> = (0..12).map(|i| round(8.0 + 12.0 * (i % 6) as f64, 10.0 + 20.0 * (i / 6) as f64, 3.0)).collect();
    let was = kernel::prism(&rect(0.0, 0.0, 80.0, 40.0), &holes, 10.0).unwrap();
    let mut now = was.clone();
    now.drill([14.0, 20.0, 0.0], [0.0, 0.0, 1.0], 2.0, -1.0, 11.0).unwrap();
    now.pocket(at(&now, 74.0, 20.0, 10.0), &rect(72.0, 17.0, 5.0, 5.0), 4.0).unwrap();
    pairs.push(("box", was, now));
    // a cylinder with a pocket in its end and a hole along it
    let was = kernel::prism(&round(3.0, -7.0, 20.0), &[], 30.0).unwrap();
    let mut now = was.clone();
    now.pocket(at(&now, 3.0, -7.0, 30.0), &rect(0.0, -10.0, 6.0, 6.0), 12.0).unwrap();
    pairs.push(("cylinder", was, now));
    // several faces on the same planes: six bosses of the same height, one is cut in, and a new
    // one that stands level with them
    let mut was = kernel::prism(&rect(0.0, 0.0, 70.0, 30.0), &[], 5.0).unwrap();
    for i in 0..6 {
        was.boss(at(&was, 69.0, 29.0, 5.0), &rect(2.0 + 11.0 * i as f64, 2.0, 7.0, 7.0), 6.0).unwrap();
    }
    let mut now = was.clone();
    now.pocket(at(&now, 5.0, 5.0, 11.0), &rect(4.0, 4.0, 2.0, 2.0), 3.0).unwrap();
    now.boss(at(&now, 69.0, 29.0, 5.0), &rect(20.0, 15.0, 9.0, 9.0), 6.0).unwrap();
    pairs.push(("bosses", was, now));
    // many triangles: 40 holes
    let holes: Vec<_> = (0..40).map(|i| round(6.0 + 10.0 * (i % 10) as f64, 6.0 + 10.0 * (i / 10) as f64, 3.5)).collect();
    let was = kernel::prism(&rect(0.0, 0.0, 102.0, 60.0), &holes, 7.0).unwrap();
    let mut now = was.clone();
    now.pocket(at(&now, 50.0, 50.0, 7.0), &round(50.0, 50.0, 5.0), 3.0).unwrap();
    pairs.push(("many", was, now));

    let mut most = 0;
    for (name, was, now) in &pairs {
        let from_file = [0.0004, 0.005];
        let mesh = |b: &Body| b.mesh_checked_rel(chord_of(b, from_file), kernel::MESH_REL).unwrap();
        let (old, new) = (mesh(was), mesh(now));
        most = most.max(old.triangles.len());
        let usual = 2.0 * chord_of(now, from_file);
        // the distance the program takes, and ones where many triangles are near or none is
        for near in [usual, 0.0, 1e-9, 0.3, 5.0, 200.0] {
            let map = traced(was, &old, now, &new, near);
            assert_eq!(map, traced_all_pairs(was, &old, now, &new, near), "{name}, near {near}");
            if near == usual {
                assert!(map.iter().filter(|f| f.is_some()).count() >= was.faces.len(), "{name}: {map:?}");
                assert!(map.iter().any(|f| f.is_none()), "{name}: {map:?}");
            }
        }
        // the other way round, and the body with itself
        assert_eq!(traced(now, &new, was, &old, usual), traced_all_pairs(now, &new, was, &old, usual), "{name}, back");
        assert_eq!(traced(was, &old, was, &old, usual), (0..was.faces.len()).map(Some).collect::<Vec<_>>(), "{name}, itself");
        // no triangles
        let none = Mesh::default();
        assert_eq!(traced(was, &none, now, &new, usual), traced_all_pairs(was, &none, now, &new, usual), "{name}, none");
    }
    assert!(most >= 2000, "the largest body has only {most} triangles");
}
