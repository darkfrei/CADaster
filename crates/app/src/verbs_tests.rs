// tests of the commands space:verb { ... }: every entry of the table against the line of before (the same inner line, the same bodies), files
// written and read again, the converter with every example, and every kind of refusal with its text
use super::*;
use crate::app::App;
use crate::luaml::{read_commands, Piece};
use crate::project::Kind as Row;
use crate::settings::Settings;
use crate::verbs_files::{converted, is_new, old_text, steps, written};

fn app() -> App {
    App::new(Settings::defaults())
}

fn one(text: &str) -> Command {
    match read_commands(text).unwrap_or_else(|f| panic!("{text}: {f}")).remove(0) {
        Piece::Command(c) => c,
        p => panic!("{p:?}"),
    }
}

fn lines(text: &str) -> Vec<String> {
    to_lines(&one(text)).unwrap_or_else(|f| panic!("{text}: {f}"))
}

fn why(text: &str) -> String {
    match read_commands(text) {
        Err(f) => f.to_string(),
        Ok(p) => match &p[0] {
            Piece::Command(c) => to_lines(c).map(|l| format!("NOT REFUSED: {l:?}")).unwrap_or_else(|f| f.to_string()),
            _ => String::from("a note"),
        },
    }
}

fn new_of(line: &str) -> String {
    command_of(line).unwrap_or_else(|| panic!("{line}: no command says this")).to_string()
}

/// every part with its volume, to the last bit
fn bodies(a: &App) -> Vec<(String, u64)> {
    a.project.nodes.iter().filter_map(|n| match &n.kind {
        Row::Part(d) => d.part.as_ref().map(|p| (n.name.clone(), p.volume.to_bits())),
        _ => None,
    }).collect()
}

fn run_old(a: &mut App, text: &str) {
    for l in crate::pairs::commands_of(text).into_iter().map(str::trim).filter(|l| !l.is_empty()) {
        assert!(a.run_typed(l), "{l}: {}", a.note);
    }
}

fn run_text(a: &mut App, text: &str) {
    let mut bad = String::new();
    a.run_commands(text, &mut |a, l| a.run_typed(l), &mut |a, c| {
        if a.note.starts_with('!') {
            bad = format!("{c}: {}", a.note);
        }
        bad.is_empty()
    });
    assert!(bad.is_empty(), "{bad}");
}

const BLOCK: &str = "rect from 0 0 to 40 30; extrude height 20";
const TWO: &str = "part name Plate; rect from 0 0 to 60 40; extrude height 10; sketch xy; circle at 20 20 radius 5; extrude new height 30";
const FACED: &str = "rect from 0 0 to 40 30; extrude height 20; sketch cut on 1 face top; circle at 20 15 radius 5";
const DRAWN: &str = "sketch xy name S; rect from 0 0 to 50 30; circle at 10 10 radius 2";

/// no script of the old reference shows them; their examples are read and come back like all others
const UNSHOWN: [&str; 32] = [
    "param:reset", "mesh:open", "mesh:section", "mesh:recognize", "measure:compare", "measure:radius", "measure:size", "measure:volume", "project:about",
    "sketch:draw_style", "body:prove", "body:delete_faces", "body:move_faces", "part:list", "part:set", "part:replace", "array:helix", "array:along", "negative:remove", "gears:list", "sheet:clashes", "fasteners:remove_thread", "pins:pin", "pins:dowel", "profiles:bar", "profiles:list", "profiles:switch", "profiles:cutlist", "mesh:holes", "mesh:surfaces", "measure:face", "measure:edge",
];

/// (what stands there, the line of before, the command): all three families, every command of them
const PAIRS: &[(&str, &str, &str)] = &[
    // sketch
    ("", "sketch xy name Base", "sketch:new { on = \"xy\", name = \"Base\" }"),
    ("sketch xy; rect from 0 0 to 10 10", "sketch select real", "sketch:select { kind = \"real\" }"),
    ("", "sketch", "sketch:new {}"),
    ("", "sketch xz origin_lines on name Base; sketch xy origin_lines off", "sketch:new { on = \"xz\", origin_lines = true, name = \"Base\" } sketch:new { on = \"xy\", origin_lines = false }"),
    ("", "sketch origin 0 0 10 x_axis 1 0 0 y_axis 0 1 0 normal 0 0 1 name \"On top\"", "sketch:new { on = {\"plane\", origin = {0, 0, 10}, x_axis = {1, 0, 0}, y_axis = {0, 1, 0}, normal = {0, 0, 1}}, name = \"On top\" }"),
    ("", "sketch at 0 0 10 direction 1 0 1", "sketch:new { on = {\"aimed\", at = {0, 0, 10}, direction = {1, 0, 1}} }"),
    ("", "sketch at 0 0 10 towards 40 0 50", "sketch:new { on = {\"aimed\", at = {0, 0, 10}, towards = {40, 0, 50}} }"),
    (BLOCK, "sketch cut on 1 face top; circle at 10 10 radius 3; extrude height 4 cut; sketch cut on 2 face floor; circle at 10 10 radius 1; extrude height 2 cut; sketch add on 1 face bottom", "sketch:new { on = {\"top\", step = 1}, mode = \"cut\" } sketch:circle { at = {10, 10}, radius = 3 } body:extrude { height = 4, mode = \"cut\" } sketch:new { on = {\"floor\", step = 2}, mode = \"cut\" } sketch:circle { at = {10, 10}, radius = 1 } body:extrude { height = 2, mode = \"cut\" } sketch:new { on = {\"bottom\", step = 1}, mode = \"add\" }"),
    (BLOCK, "sketch cut origin 0 0 20 normal 0 0 1; circle at 9 9 radius 2; extrude height 3 cut", "sketch:new { mode = \"cut\", on = {\"plane\", origin = {0, 0, 20}, normal = {0, 0, 1}} } sketch:circle { at = {9, 9}, radius = 2 } body:extrude { height = 3, mode = \"cut\" }"),
    ("", "rect from 0 0 to 80 50; extrude height 5", "sketch:rect { to = {80, 50}, from = {0, 0} } body:extrude { height = 5 }"),
    ("", "rect x 0 y -20 width 80 height 40; extrude height 5", "sketch:rect { from = {0, -20}, size = {80, 40} } body:extrude { height = 5 }"),
    ("", "circle at 3 4 radius 5; extrude height 5", "sketch:circle { at = {3, 4}, radius = 5 } body:extrude { height = 5 }"),
    ("", "circle diameter 10; extrude height 5", "sketch:circle { diameter = 10 } body:extrude { height = 5 }"),
    ("", "ngon at 1 2 sides 5 across 30 turn 12; extrude height 5", "sketch:polygon { at = {1, 2}, count = 5, across = 30, angle = 12 } body:extrude { height = 5 }"),
    ("", "poly points 0 0 20 0 arc 20 10 around 20 5 left points 0 10 arc 0 0 around 0 5 left; extrude height 3", "sketch:outline { path = {{0, 0}, {20, 0}, {\"arc\", to = {20, 10}, center = {20, 5}, turn = \"left\"}, {0, 10}, {\"arc\", to = {0, 0}, center = {0, 5}, turn = \"left\"}} } body:extrude { height = 3 }"),
    ("", "poly points 60 -20 100 -20 spline 124 -8 110 10 120 26 smooth start points 60 26; extrude height 8", "sketch:outline { path = {{60, -20}, {100, -20}, {\"spline\", through = {{124, -8}, {110, 10}, {120, 26}}, smooth = \"start\"}, {60, 26}} } body:extrude { height = 8 }"),
    ("", "poly points 0 0 20 0 parabola 0 20 apex 20 20; extrude height 8", "sketch:outline { path = {{0, 0}, {20, 0}, {\"parabola\", to = {0, 20}, apex = {20, 20}}} } body:extrude { height = 8 }"),
    ("", "poly points 0 0 20 0 conic 0 20 apex 20 20 rho 0.4; extrude height 8", "sketch:outline { path = {{0, 0}, {20, 0}, {\"conic\", to = {0, 20}, apex = {20, 20}, rho = 0.4}} } body:extrude { height = 8 }"),
    ("", "poly points 10 0 ellipse -10 0 around 0 0 radii 10 6 left; extrude height 8", "sketch:outline { path = {{10, 0}, {\"ellipse\", to = {-10, 0}, center = {0, 0}, radii = {10, 6}, turn = \"left\"}} } body:extrude { height = 8 }"),
    ("", "chain points 0 0 0 20 30 20", "sketch:chain { path = {{0, 0}, {0, 20}, {30, 20}} }"),
    ("", "line from 0 0 to 10 5 aux; line from 0 0 to 5 5 centre", "sketch:line { from = {0, 0}, to = {10, 5}, style = \"aux\" } sketch:line { from = {0, 0}, to = {5, 5}, style = \"center\" }"),
    ("", "line from 0 0 angle 30 length 40; line from 0 0 angle -45.5 to 20 -3 aux; line from 5 -3 angle 90 onto line 0", "sketch:line { from = {0, 0}, angle = 30, length = 40 } sketch:line { from = {0, 0}, to = {20, -3}, style = \"aux\", angle = -45.5 } sketch:line { from = {5, -3}, angle = 90, onto = {\"line\", id = 0} }"),
    (DRAWN, "line touching circle 0 angle 30 length 40 near 90 60; line touching circle 0 parallel line 0 to 90 60; circle at 90 90 radius 4; line touching circle 0 circle 1 near 20 25 90 95; line from 0 0 touching circle 1 near 85 90", "sketch:line { angle = 30, length = 40, touching = {\"circle\", id = 0}, near = {{90, 60}} } sketch:line { to = {90, 60}, parallel = {\"line\", id = 0}, touching = {\"circle\", id = 0} } sketch:circle { at = {90, 90}, radius = 4 } sketch:line { touching = {{\"circle\", id = 0}, {\"circle\", id = 1}}, near = {{20, 25}, {90, 95}} } sketch:line { from = {0, 0}, touching = {\"circle\", id = 1}, near = {{85, 90}} }"),
    ("", "spline points 0 0 30 0 30 20 closed; extrude height 4", "sketch:spline { through = {{0, 0}, {30, 0}, {30, 20}}, closed = true } body:extrude { height = 4 }"),
    ("", "spline points 0 0 20 8 40 0 start_angle 90 end_angle -90 spacing centripetal", "sketch:spline { through = {{0, 0}, {20, 8}, {40, 0}}, start_angle = 90, end_angle = -90, spacing = \"centripetal\" }"),
    ("", "line from 0 0 to 0 10; spline points 0 10 20 18 40 10 start_along line 0; spline control 0 0 5 5 10 5 15 0", "sketch:line { from = {0, 0}, to = {0, 10} } sketch:spline { through = {{0, 10}, {20, 18}, {40, 10}}, start_along = 0 } sketch:spline { control = {{0, 0}, {5, 5}, {10, 5}, {15, 0}} }"),
    ("", "ellipse at 1 2 radii 20 8 angle 30; extrude height 4", "sketch:ellipse { at = {1, 2}, radii = {20, 8}, angle = 30 } body:extrude { height = 4 }"),
    ("", "ellipse at 0 0 radii 20 8 from_angle 0 to_angle 90", "sketch:ellipse { at = {0, 0}, radii = {20, 8}, arc = {0, 90} }"),
    ("", "parabola vertex 0 0 focus 0 3 height 20 half right; parabola vertex 0 0 focus 0 3 from -5 to 9; parabola through 0 5 10 0 20 5 angle 90", "sketch:parabola { vertex = {0, 0}, focus = {0, 3}, height = 20, half = \"right\" } sketch:parabola { vertex = {0, 0}, focus = {0, 3}, reach = {-5, 9} } sketch:parabola { through = {{0, 5}, {10, 0}, {20, 5}}, angle = 90 }"),
    ("", "conic from 0 0 to 30 0 apex 15 20 rho 0.4", "sketch:conic { from = {0, 0}, to = {30, 0}, apex = {15, 20}, rho = 0.4 }"),
    ("", "text \"M8 x 1\" at 5 12 height 8 stroke 1.2 spacing 1 align center angle 90 form outline; extrude height 1", "sketch:text { text = \"M8 x 1\", at = {5, 12}, height = 8, stroke = 1.2, spacing = 1, align = \"center\", angle = 90, form = \"outline\" } body:extrude { height = 1 }"),
    ("chain points 0 0 10 12 20 0; line from 4 5 to 16 5", "offset distance 1 side around corners round source keep; extrude new height 2", "sketch:offset { distance = 1, side = \"around\", corners = \"round\", source = \"keep\" } body:extrude { mode = \"new\", height = 2 }"),
    (DRAWN, "offset distance 1 side out line 0 circle 0", "sketch:offset { distance = 1, side = \"out\", lines = {0}, circles = {0} }"),
    (DRAWN, "aux at 0 0 dir 1 1; aux helper 0 off", "sketch:helper { at = {0, 0}, direction = {1, 1} } sketch:remove_helper { helper = 0 }"),
    (DRAWN, "aux lines 1,2 on; aux lines 1 off; aux circles 0 centre", "sketch:style { lines = {1, 2}, style = \"aux\" } sketch:style { lines = 1, style = \"drawn\" } sketch:style { circles = {0}, style = \"center\" }"),
    (DRAWN, "extrude height 5 shift 11.5 back 3", "body:extrude { height = 5, shift = 11.5, back = 3 }"),
    (DRAWN, "extrude height 7 each_side; make height 2 each_side", "body:extrude { height = 7, each_side = true } body:extrude_each { height = 2, each_side = true }"),
    (DRAWN, "extrude height 14 symmetric; make height 4 shift -20", "body:extrude { height = 14, symmetric = true } body:extrude_each { height = 4, shift = -20 }"),
    // the corner of two lines rounded
    (DRAWN, "roundcorner line 0 1 radius 4", "sketch:round_corner { lines = {0, 1}, radius = 4 }"),
    (DRAWN, "len line 0 length 60; dia circle 0 diameter 6; extrude height 5", "sketch:set_line { line = 0, length = 60 } sketch:set_circle { circle = 0, diameter = 6 } body:extrude { height = 5 }"),
    (DRAWN, "moveline line 0 by 5 5; movecircle circle 0 by 12 9; extrude height 5", "sketch:move_line { line = 0, by = {5, 5} } sketch:move_circle { circle = 0, by = {12, 9} } body:extrude { height = 5 }"),
    (DRAWN, "aux at 0 0 dir 1 1; aux at 0 0 dir 1 0; aux helper 0 turn 30 about 5 5; movepiece helper 1 by 0 5; delete line 1 helper 0; delete helper 1", "sketch:helper { at = {0, 0}, direction = {1, 1} } sketch:helper { at = {0, 0}, direction = {1, 0} } sketch:turn_helper { helper = 0, turn = 30, about = {5, 5} } sketch:move_pieces { helpers = {1}, by = {0, 5} } sketch:delete_lines { lines = {1}, helpers = {0} } sketch:delete_helpers { helpers = {1} }"),
    // lines and circles deleted
    (DRAWN, "delete line 0; delete circle 0", "sketch:delete_lines { lines = {0} } sketch:delete_circles { circles = {0} }"),
    (DRAWN, "movepiece line 1 circle 0 from 0 0 to 5 2.5; aux at 0 0 dir 0 1; mirrorpiece line 1 2 circle 0 about helper 0; mirrorpiece line 1 helper 0 about line 2; mirrorpiece circle 0 about helper 0 about line 2", "sketch:move_pieces { lines = {1}, circles = {0}, from = {0, 0}, to = {5, 2.5} } sketch:helper { at = {0, 0}, direction = {0, 1} } sketch:mirror_pieces { lines = {1, 2}, circles = {0}, about = {\"helper\", id = 0} } sketch:mirror_pieces { lines = {1}, helpers = {0}, about = {\"line\", id = 2} } sketch:mirror_pieces { circles = {0}, about = {{\"helper\", id = 0}, {\"line\", id = 2}} }"),
    (DRAWN, "movepiece line 1 circle 0 by 5 0; movepiece start 3 end 0 by 0 4", "sketch:move_pieces { lines = {1}, circles = {0}, by = {5, 0} } sketch:move_pieces { starts = {3}, ends = {0}, by = {0, 4} }"),
    (DRAWN, "len line 0 length 60; dia circle 0 diameter 6; delete size line 0 circle 0", "sketch:set_line { line = 0, length = 60 } sketch:set_circle { circle = 0, diameter = 6 } sketch:delete_sizes { lines = {0}, circles = {0} }"),
    ("", "chain points 0 0 20 0 arc 20 10 around 20 5 left points 0 10", "sketch:chain { path = {{0, 0}, {20, 0}, {\"arc\", to = {20, 10}, center = {20, 5}, turn = \"left\"}, {0, 10}} }"),
    (DRAWN, "mark name A at 15 20; mark name \"B 1\" at 1 2; mark name A off", "sketch:mark { name = \"A\", at = {15, 20} } sketch:mark { name = \"B 1\", at = {1, 2} } sketch:remove_mark { name = \"A\" }"),
    (DRAWN, "regions; clear", "sketch:regions {} sketch:clear {}"),
    // pulls
    ("rect from 0 0 to 20 20", "extrude height -10 twist 30", "body:extrude { height = -10, twist = 30 }"),
    ("rect from 0 0 to 20 20", "extrude", "body:extrude {}"),
    ("rect from 0 0 to 40 20", "extrude height 10 lean_line 0 45 2 45", "body:extrude { height = 10, lean_lines = {{0, 45}, {2, 45}} }"),
    ("poly points 8 0 20 0 20 20 12 20", "extrude height 12 reach_line 0 20 lean_line 3 -18.100509558", "body:extrude { height = 12, reach_lines = {{0, 20}}, lean_lines = {{3, -18.100509558}} }"),
    ("circle at 0 0 radius 10; chain points 8 -20 8 20", "extrude height 3 regions at -1 0 lean_line 0 10 lean_circle 0 35", "body:extrude { height = 3, regions = {{-1, 0}}, lean_lines = {{0, 10}}, lean_circles = {{0, 35}} }"),
    ("circle at 0 0 radius 10", "extrude height 3 reach_circle 0 2", "body:extrude { height = 3, reach_circles = {{0, 2}} }"),
    ("rect from 0 0 to 100 60; circle at 50 30 radius 10", "extrude height 10 regions 2", "body:extrude { height = 10, regions = {2} }"),
    ("circle at 0 0 radius 10; circle at 10 0 radius 10", "extrude height 5 regions 1.2", "body:extrude { height = 5, regions = {\"1.2\"} }"),
    ("rect from 0 0 to 40 30; rect from 20 10 to 70 50", "extrude height 10 outline 1 outline line 4", "body:extrude { height = 10, outlines = {1, {\"line\", id = 4}} }"),
    ("rect from 0 0 to 40 30; circle at 20 10 radius 5", "extrude height 10 outline 1 hole circle 0 inner ignore", "body:extrude { height = 10, outlines = 1, holes = {{\"circle\", id = 0}}, inner_outlines = \"ignore\" }"),
    ("rect from 0 0 to 40 30; chain points 40 0 70 0 70 30 40 30", "extrude height 1 run 0 4", "body:extrude { height = 1, runs = {0, 4} }"),
    ("circle at 0 0 radius 20; extrude height 9; sketch cut on 1; circle at 0 0 radius 18", "extrude height 3 cut regions rest", "body:extrude { height = 3, mode = \"cut\", regions = \"rest\" }"),
    ("rect from 0 0 to 60 40; extrude height 10; sketch origin 0 0 -5 normal 0 0 1; circle at 20 20 radius 3", "extrude height 30 cut anywhere row \"Part.1\"", "body:extrude { height = 30, mode = \"cut\", anywhere = true, row = \"Part.1\" }"),
    ("sketch xy name Base; rect from 0 0 to 30 20; circle at 50 10 radius 4", "make height 12 angle 5 sketches \"Base\"", "body:extrude_each { height = 12, lean = 5, sketches = \"Base\" }"),
    ("poly points 5 0 8 0 8 3 5 3", "revolve", "body:revolve {}"),
    ("circle radius 20; extrude height 30; sketch xz; rect from 15 10 to 25 15", "revolve cut", "body:revolve { mode = \"cut\" }"),
    ("poly points 5 0 6 0 6 1 5 1", "helix pitch 3 turns 4", "body:helix { turns = 4, pitch = 3 }"),
    ("rect from 0 0 to 40 40; extrude height 10; sketch cut on 1 face top; circle at 20 20 radius 18", "conecut angle 30", "body:cone_cut { slope = 30 }"),
    (FACED, "extrude height 5 cut", "body:extrude { height = 5, mode = \"cut\" }"),
    (FACED, "extrude cut through", "body:extrude { mode = \"cut\", through = true }"),
    (BLOCK, "negative hole diameter 5 through at 20 15 20 of Part.1; negative change row \"Hole D5.1\" diameter 6.5 countersink_diameter 12 countersink_angle 90; negative change row \"Hole D6,5.1\" depth 7 mouth plain bottom cone 118", "negative:hole { row = \"Part.1\", diameter = 5, through = true, at = {20, 15, 20} } negative:change { tool = \"Hole D5.1\", diameter = 6.5, mouth = {\"countersink\", diameter = 12, angle = 90} } negative:change { tool = \"Hole D6,5.1\", depth = 7, mouth = \"plain\", bottom = {\"cone\", angle = 118} }"),
    ("rect from 0 0 to 20 20; extrude height 10; activate row Part.1", "edit sketch 1; extrude height 15", "body:edit_step { step = 1 } body:extrude { height = 15 }"),
    // booleans
    (TWO, "cut row Plate.1 by Part.1", "body:cut { row = \"Plate.1\", tool = \"Part.1\" }"),
    (TWO, "fuse row Plate.1 with Part.1; combine row Plate.1", "body:fuse { tool = \"Part.1\", row = \"Plate.1\" } body:uncombine { row = \"Plate.1\" }"),
    (TWO, "common row Plate.1 with Part.1", "body:common { row = \"Plate.1\", tool = \"Part.1\" }"),
    (TWO, "cut row Plate.1 by Part.1 at 10 0 -5 at 20 0 -5 normal 0.2 0 1 turn 30 apply drop_tools", "body:cut { row = \"Plate.1\", tool = \"Part.1\", apply = true, drop_tools = true, places = {{at = {10, 0, -5}}, {at = {20, 0, -5}, normal = {0.2, 0, 1}, turn = 30}} }"),
    (TWO, "cut row Plate.1 by Part.1; apply row Plate.1 tools Part.1", "body:cut { row = \"Plate.1\", tool = \"Part.1\" } body:apply { row = \"Plate.1\", tools = {\"Part.1\"} }"),
    // fillets, chamfers
    (BLOCK, "edges near 20 0 20; fillet radius 3 edge 7 2", "body:edges { near = {20, 0, 20} } body:fillet { radius = 3, edges = {7, 2} }"),
    (BLOCK, "fillet radius 5 between 1 top 1 side 0 chain on tolerance 0.0001; fillet change step 2 radius 4; fillet remove step 2", "body:fillet { radius = 5, between = {{\"top\", step = 1}, {\"side\", step = 1, line = 0}}, chain = true, tolerance = 0.0001 } body:change_fillet { step = 2, radius = 4 } body:remove_fillet { step = 2 }"),
    (BLOCK, "fillet radius 3 between top side 0 between 1 top 1 side 2 chain off", "body:fillet { radius = 3, between = {{\"top\", {\"side\", line = 0}}, {{\"top\", step = 1}, {\"side\", step = 1, line = 2}}}, chain = false }"),
    ("rect from 0 0 to 40 30; extrude height 20; sketch add on 1 face top; circle at 20 15 radius 8; extrude height 10", "fillet radius 2 between 2 top 2 circle 0", "body:fillet { radius = 2, between = {{\"top\", step = 2}, {\"round\", step = 2, circle = 0}} }"),
    (BLOCK, "chamfer size 2 near 20 0 20 near 20 30 20; chamfer change step 2 size 5 angle 30; chamfer change step 2 flip on; chamfer remove step 2", "body:chamfer { size = 2, near = {{20, 0, 20}, {20, 30, 20}} } body:change_chamfer { step = 2, size = 5, slope = 30 } body:change_chamfer { step = 2, flip = true } body:remove_chamfer { step = 2 }"),
    (BLOCK, "chamfer size 5 size2 2 edge 7", "body:chamfer { size = 5, second_size = 2, edges = 7 }"),
    // rows
    ("part name Leg; rect from 0 0 to 10 10; extrude height 50", "move row Sketch.1 to Leg.1; assembly name Frame; move row Leg.1 to Frame.1; instance row Leg.1; copy row Leg.1 sketches; copy row Frame.1 parts copies sketches; copy row Frame.1 parts instances own \"Leg.1\"; move row Leg.2 to root", "row:move { row = \"Sketch.1\", into = \"Leg.1\" } assembly:new { name = \"Frame\" } row:move { row = \"Leg.1\", into = \"Frame.1\" } row:instance { row = \"Leg.1\" } row:copy { row = \"Leg.1\", sketches = true } row:copy { row = \"Frame.1\", parts = \"copies\", sketches = true } row:copy { row = \"Frame.1\", parts = \"instances\", own = {\"Leg.1\"} } row:move { row = \"Leg.2\", into = \"root\" }"),
    (BLOCK, "copy row Part.1; rename row Part.2 to \"Back Wall\"; rename row \"Back Wall.1\" to Rear exact_name; place row Part.1 Rear dx 5 dz -2; turn row Rear axis x angle 30 center 0 0 5; hide row \"Part.1\" \"Rear\"; show row Rear", "row:copy { row = \"Part.1\" } row:rename { row = \"Part.2\", name = \"Back Wall\" } row:rename { row = \"Back Wall.1\", name = \"Rear\", exact = true } row:place { row = {\"Part.1\", \"Rear\"}, by = {5, 0, -2} } row:turn { row = \"Rear\", axis = \"x\", angle = 30, center = {0, 0, 5} } row:hide { row = {\"Part.1\", \"Rear\"} } row:show { row = \"Rear\" }"),
    (BLOCK, "select row Part.1; copy; select off; activate root; activate row Part.1; mirror plane yz row Part.2; mirror off row Part.2; lay plane xz row Part.2; delete row Part.2", "row:select { row = \"Part.1\" } row:copy {} row:select_none {} row:activate_top {} row:activate { row = \"Part.1\" } row:mirror { row = \"Part.2\", plane = \"yz\" } row:unmirror { row = \"Part.2\" } row:lay { row = \"Part.2\", plane = \"xz\" } row:delete { row = \"Part.2\" }"),
    (BLOCK, "mirror join row \"Part.1\" about face near 0 5 5 at 0; mirror replace row \"Part.1\" about plane yz at 1 keep 5 0 0; mirror part row \"Part.1\" about through 0 0 0 normal 1 1 0", "row:mirror_join { row = \"Part.1\", about = {\"face\", point = {0, 5, 5}, at = 0} } row:mirror_replace { row = \"Part.1\", about = {\"plane\", plane = \"yz\", at = 1}, keep = {5, 0, 0} } row:mirror_part { row = \"Part.1\", about = {\"through\", point = {0, 0, 0}, normal = {1, 1, 0}} }"),
    (TWO, "mirror join row \"Plate.1\" \"Part.1\" about plane yz at -100 others new", "row:mirror_join { rows = {\"Plate.1\", \"Part.1\"}, about = {\"plane\", plane = \"yz\", at = -100}, others = \"new\" }"),
    (BLOCK, "move row Sketch.1 to Part.1; eye sketches off row Part.1; eye sketches on row Part.1; color hex #c04020 row Part.1; color off row Part.1; material name \"Steel S235\" row Part.1; material off row Part.1; instance row Part.1; own row Part.1.1 name Cover", "row:move { row = \"Sketch.1\", into = \"Part.1\" } row:hide_sketches { row = \"Part.1\" } row:show_sketches { row = \"Part.1\" } row:color { row = \"Part.1\", color = \"#c04020\" } row:remove_color { row = \"Part.1\" } row:material { row = \"Part.1\", material = \"Steel S235\" } row:remove_material { row = \"Part.1\" } row:instance { row = \"Part.1\" } row:make_own { row = \"Part.1.1\", name = \"Cover\" }"),
    ("", "part name Plate; rect from 0 0 to 5 5; extrude height 5; undo; extrude height 6; list; up axis z; refused", "part:new { name = \"Plate\" } sketch:rect { from = {0, 0}, to = {5, 5} } body:extrude { height = 5 } project:undo {} body:extrude { height = 6 } project:list {} project:up { axis = \"z\" } project:refused {}"),
    // vases
    ("", "vase.make section lobes 8 depth 4 height 80 radius_at 0 35 40 50 80 36 wall 1.6 floor 2 twist 45 name \"Night Star\"", "vase:make { name = \"Night Star\", section = {\"lobes\", count = 8, depth = 4}, height = 80, radius_at = {{0, 35}, {40, 50}, {80, 36}}, wall = 1.6, floor = 2, twist = 45 }"),
    ("", "vase.make section star 6 inner 26 round 2 radius 34 height 50 twist_at 0 0 25 30 50 0; vase.change row Vase.1 inner 24; vase.change row Vase.1 section polygon 5 round 1; vase.list row Vase.1", "vase:make { section = {\"star\", count = 6, inner_radius = 26, corner_radius = 2}, radius = 34, height = 50, twist_at = {{0, 0}, {25, 30}, {50, 0}} } vase:change { row = \"Vase.1\", section = {inner_radius = 24} } vase:change { row = \"Vase.1\", section = {\"polygon\", count = 5, corner_radius = 1} } vase:list { row = \"Vase.1\" }"),
    ("sketch xy; ellipse at 0 0 radii 20 12", "vase.make section sketch height 40; vase.make section circle radius_at 0 20 40 30 between straight tolerance 0.0001; vase.change row Vase.2 height 50 wall 1 floor 0", "vase:make { section = \"sketch\", height = 40 } vase:make { section = \"circle\", radius_at = {{0, 20}, {40, 30}}, between = \"straight\", tolerance = 0.0001 } vase:change { row = \"Vase.2\", height = 50, wall = 1, floor = 0 }"),
    ("sketch xy name Way; chain points 20 0 30 20 22 40", "vase.make section circle radius_from Way.1", "vase:make { section = \"circle\", radius_from = \"Way.1\" }"),
    ("", "vase.make section polygon 4 round 2 height 30 radius 15 twist 40 counter ratio golden if_refused pair; vase.change row Vase.1 counter 15; vase.change row Vase.1 counter_at 0 0 15 10 30 25; vase.change row Vase.1 counter ratio 3/2; vase.change row Vase.1 counter off", "vase:make { section = {\"polygon\", count = 4, corner_radius = 2}, height = 30, radius = 15, twist = 40, counter_ratio = \"golden\", if_not_united = \"pair\" } vase:change { row = \"Vase.1\", counter = 15 } vase:change { row = \"Vase.1\", counter_at = {{0, 0}, {15, 10}, {30, 25}} } vase:change { row = \"Vase.1\", counter_ratio = \"3/2\" } vase:change { row = \"Vase.1\", counter = \"none\" }"),
    // a chain of links
    ("sketch xy; rect from -10 -3 to 10 3; extrude height 4; sketch xy; line from 0 0 to 160 0", "hinge row Part.1 a -8 0 0 b 8 0 0 axis 0 0 1; array row Part.1 chain Sketch.2 fit start 0 reverse off over off; array row Array.1 apart; hinge row Part.1 off", "part:hinges { row = \"Part.1\", first = {-8, 0, 0}, second = {8, 0, 0}, axis = {0, 0, 1} } array:chain { row = \"Part.1\", sketch = \"Sketch.2\", fit = true, start = 0, reverse = false, over = false } array:apart { row = \"Array.1\" } part:no_hinges { row = \"Part.1\" }"),
    // the numbers of the build
    (BLOCK, "precision new 0.0001; precision between finer; precision 0.0002 row \"Part.1\"; precision; set names.number", "project:precision_new { value = 0.0001 } project:precision_between { which = \"finer\" } project:precision { row = \"Part.1\", value = 0.0002 } project:precisions {} setting:get { name = \"names.number\" }"),
];

#[test]
fn every_pair_says_the_same_and_makes_the_same_bodies() {
    let mut wrong = vec![];
    for (before, old, new) in PAIRS {
        let done = std::panic::catch_unwind(|| {
            let (mut a, mut b) = (app(), app());
            run_old(&mut a, before);
            run_old(&mut b, before);
            run_old(&mut a, old);
            run_text(&mut b, new);
            assert_eq!(bodies(&a), bodies(&b));
            assert_eq!(a.project.recipe(), b.project.recipe());
            assert_eq!(a.project.list(), b.project.list());
        });
        if let Err(e) = done {
            wrong.push(format!("{old}\n  {new}\n  {}", e.downcast_ref::<String>().map_or("", String::as_str)));
        }
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), PAIRS.len(), wrong.join("\n"));
}

#[test]
fn every_entry_has_a_pair_and_an_example_that_reads() {
    let told: String = PAIRS.iter().map(|p| p.2.to_string()).chain(shown_scripts().iter().map(|s| converted(s).0)).collect();
    // (they write files, or belong to a window or a script)
    let apart = ["file", "setting", "script", "window", "ribbon", "table", "view", "picture"];
    let mut missing: Vec<String> = vec![];
    for v in VERBS {
        let name = format!("{}:{}", v.space, v.verb);
        missing.extend((!(told.contains(&format!("{name} {{")) || apart.contains(&v.space) || UNSHOWN.contains(&name.as_str()))).then(|| name.clone()));
        let l = lines(v.example);
        let c = command_of(&l[0]).unwrap_or_else(|| panic!("{name}: {} does not come back", l[0]));
        assert_eq!(to_lines(&c).unwrap(), l, "{name}");
        assert!(about(v).contains(&name) && !v.about.is_empty(), "{name}");
        let mut names: Vec<&str> = v.names.iter().chain(COMMON).map(|n| n.name).collect();
        names.sort();
        assert!(names.windows(2).all(|w| w[0] != w[1]), "{name}: {names:?}");
    }
    assert!(missing.is_empty(), "no script shows {missing:?}");
    assert_eq!(lines("setting:set { name = \"view.tint_hue\", value = 200 }"), ["set view.tint_hue 200"]);
    assert_eq!(lines("setting:set { name = \"view.seams\", value = true }"), ["set view.seams on"]);
    assert_eq!(lines("file:step { file = \"a b.step\", row = \"Part.1\" }"), ["step file \"a b.step\" row \"Part.1\""]);
}

#[test]
fn what_must_be_active_can_be_named() {
    let mut a = app();
    run_text(&mut a, "sketch:new { name = \"A\" } sketch:new { name = \"B\" } sketch:rect { sketch = \"A.1\", from = {0, 0}, to = {10, 10} } body:extrude { height = 5, sketch = \"A.1\" }
        sketch:circle { sketch = \"B.1\", radius = 3 } body:extrude { sketch = \"B.1\", height = 9 } body:fillet { row = \"Part.1\", radius = 1, edges = {7} } sketch:new { row = \"Part.2\", on = {\"top\", step = 1}, mode = \"add\" }");
    let v: Vec<f64> = bodies(&a).iter().map(|b| f64::from_bits(b.1)).collect();
    assert!((v[0] - (500.0 - 10.0 * (1.0 - std::f64::consts::FRAC_PI_4))).abs() < 1e-6 && (v[1] - 81.0 * std::f64::consts::PI).abs() < 1e-6, "{v:?}");
    assert_eq!(lines("body:fillet { row = \"Part.1\", radius = 1, edges = {7} }"), ["activate row \"Part.1\"", "fillet radius 1 edge 7"]);
}

#[test]
fn letters_large_and_small_and_any_order() {
    assert_eq!(lines("Sketch:RECT { To = {5, 5}, FROM = {0, 0}, style = \"AUX\" }"), ["rect from 0 0 to 5 5 aux"]);
    assert_eq!(lines("row:rename { NAME = \"Back Wall\", Row = \"Part.2\" }"), ["rename row \"Part.2\" to \"Back Wall\""]);
    // a name that is a word of the command stands in quotes inside
    assert_eq!(lines("row:rename { row = \"Part.2\", name = \"row\" }"), ["rename row \"Part.2\" to \"row\""]);
    assert_eq!(new_of("rename row \"Part.2\" to \"row\""), "row:rename { row = \"Part.2\", name = \"row\" }");
    // numbers keep their letters
    assert_eq!(new_of("circle at 10.0 -0.50 radius 1e-3"), "sketch:circle { at = {10.0, -0.50}, radius = 1e-3 }");
    assert_eq!(new_of("aux lines 2,4-6 off"), "sketch:style { lines = {2, 4, 5, 6}, style = \"drawn\" }");
    assert_eq!(new_of("place row \"A\" \"B 1\" dx 1 dy 2 dz 3 with_negatives"), "row:place { row = {\"A\", \"B 1\"}, by = {1, 2, 3}, with_negatives = true }");
}

#[test]
fn a_wrong_command_is_refused_with_the_place_and_what_is_right() {
    for (text, words) in [
        // an unknown name: the nearest one, or the name it has now
        ("sketch:circle { at = {0, 0}, radus = 5 }", &["line 1, column 30", "radus is not a name of sketch:circle", "is it radius?", "Names of sketch:circle: at, radius", "Example: sketch:circle {"][..]),
        ("body:extrude { height = 5, angle = 3 }", &["column 28", "it is called lean here"]),
        ("vase:make { section = {\"star\", points = 8} }", &["column 32", "points is not a name of \"star\"", "count, inner_radius, corner_radius"]),
        ("vase:make { section = \"star\", inner_radius = 8 }", &["inner_radius is not a name of vase:make"]),
        // an unknown command
        ("body:extrud { height = 5 }", &["there is no command body:extrud", "is it body:extrude?"]),
        ("sketch:extrude { height = 5 }", &["is it body:extrude?"]),
        ("vase:remove {}", &["there is no command vase:remove", "negative:remove"]),
        ("vase:paint {}", &["In the space vase: make, change, list"]),
        ("abc:def {}", &["The spaces: sketch, body"]),
        // a wrong kind of value
        ("sketch:circle { at = 5, radius = 5 }", &["column 22", "here stands the number 5, and it must be a point {x, y}"]),
        ("sketch:circle { at = {5, 5, 5}, radius = 5 }", &["column 22", "a point {x, y}"]),
        ("sketch:circle { radius = \"5\" }", &["a number stands without quotes: 5"]),
        ("sketch:circle { radius = true }", &["column 26", "must be a number"]),
        ("row:hide { row = 5 }", &["the name of a row in quotes"]),
        ("body:fillet { radius = 1, edges = {1.5} }", &["column 36", "whole numbers"]),
        ("body:fillet { radius = 1, between = {\"top\", {\"sid\", line = 0}} }", &["\"sid\" is not one of \"top\"", "(\"side\"?)"]),
        ("body:extrude { mode = \"subtract\" }", &["\"subtract\" is not one of \"new\", \"add\", \"cut\""]),
        ("sketch:outline { path = {{0, 0}, {\"arc\", to = {5, 5}}} }", &["center is missing in \"arc\""]),
        ("vase:make { radius_at = {0, 30} }", &["a list {{height, radius}, ...}"]),
        // what is missing, what is too much
        ("sketch:line { from = {0, 0} }", &["line 1, column 1", "to is missing in sketch:line"]),
        ("sketch:circle {}", &["one of radius, diameter is missing"]),
        ("sketch:circle { radius = 5, diameter = 10 }", &["only one of radius, diameter can be given"]),
        ("sketch:circle { 5 }", &["the number 5 stands without a name"]),
        ("row:rename { row = \"A\", name = \"say \\\"hi\\\"\" }", &["cannot have a double quote"]),
        // formulas and parameters (what they are worth: params.rs)
        ("body:extrude { height = {\"mul\", \"wall\", 2} }", &["column 33", "there is no parameter wall", "params.wall = 5"]),
        ("body:extrude { height = {\"times\", 5, 2} }", &["no operation \"times\"", "add, mul"]),
        ("body:extrude { height = \"wall\" }", &["there is no parameter wall"]),
        ("sketch:polygon { across = 5, count = {\"div\", 5, 2} }", &["this is 2.5, and it must be a whole number"]),
        ("row:hide { row = {id = \"k3f\"} }", &["the name of a row in quotes, or its handle"]),
    ] {
        let w = why(text);
        for x in words {
            assert!(w.contains(x), "{text}\n  {w}\n  lacks: {x}");
        }
    }
}

#[test]
fn a_text_is_read_whole_before_anything_is_run() {
    let mut a = app();
    for t in ["sketch:rect { from = {0, 0}, to = {5, 5} }\nbody:extrude { height = 5", "sketch:rect { from = {0, 0}, to = {5, 5} }\nfor i = 1, 3 do body:extrude { height = i } end"] {
        assert!(!a.run(t) && a.note.starts_with("! line 2") && a.note.ends_with("Nothing was run"), "{}", a.note);
        assert!(a.project.recipe().is_empty());
    }
    // a refusal of the program says the command as it is written now
    assert!(!a.run("body:fillet { radius = 2 }") && a.note.contains("Example: body:fillet {") && !a.note.contains("fillet radius 3"), "{}", a.note);
    // several commands on one line; the first that is refused ends a typed one
    assert!(!a.run("sketch:rect { from = {0, 0}, to = {5, 5} }; body:extrude { hight = 5 }; body:extrude { height = 6 }"));
    assert!(a.note.contains("is it height?") && bodies(&a).is_empty(), "{} {:?}", a.note, a.project.recipe());
}

#[test]
fn script_command_line_and_the_door_for_models() {
    let text = "sketch:rect { from = {0, 0}, to = {5, 5} } body:extrude { height = 5 }";
    let mut a = app();
    a.script(text).unwrap();
    assert_eq!(f64::from_bits(bodies(&a)[0].1), 125.0);
    // the line at the bottom of the window
    let mut b = app();
    b.cline_open();
    assert!(b.cline_text(text));
    b.key('\n');
    assert_eq!(bodies(&a), bodies(&b), "{}", b.note);
    // the MCP door: every command with its answer, the first refusal ends it
    let mut c = app();
    let ask = |t: &str| crate::mcp::J::Obj(vec![(String::from("commands"), crate::mcp::J::Str(t.to_string()))]);
    let r = crate::mcp::call(&mut c, "cad_command", &ask(&format!("-- a note\n{text}")));
    assert!(!r.failed && r.text.contains("body:extrude { height = 5 } -> "), "{}", r.text);
    assert_eq!(bodies(&a), bodies(&c));
    let r = crate::mcp::call(&mut c, "cad_command", &ask("body:fillet { radius = 1, edgs = {7} } project:undo {}"));
    assert!(r.failed && r.text.contains("is it edges?") && r.text.contains("STOPPED") && bodies(&c).len() == 1, "{}", r.text);
}

#[test]
fn a_file_is_written_in_commands_and_read_again() {
    let all = "part name Plate; rect from 0 0 to 60 40; extrude height 10; fillet radius 3 between 1 top 1 side 0; sketch xy; circle at 20 20 radius 5; extrude new height 30; cut row Plate.1 by Part.1; vase.make section lobes 5 height 40 radius 20 twist 30; place row Vase.1 dx 100; array row Part.1 line dx 20 count 2; precision new 0.0001; rename row Vase.1 to \"Tall one\"; sketch xz";
    let mut a = app();
    run_old(&mut a, all);
    // (with the labels as they are; the handles of the window: hands_tests.rs)
    assert!(a.run("set files.commands luaml") && a.run("set files.handles off"), "{}", a.note);
    let text = a.project_text();
    assert!(text.starts_with("# CADaster project, format 3\n-- ") && !text.lines().skip(1).any(|l| l.starts_with('#')), "{text}");
    for l in ["body:cut { row = \"Plate.1\", tool = \"Part.1\", hide_tool = true, make_active = true }", "vase:make { section = {\"lobes\", count = 5, depth = 4}, height = 40", "array:line { row = \"Part.1\", by = {20, 0, 0}, count = 2 }", "project:precision_new { value = 0.0001 }"] {
        assert!(text.contains(l), "{l} is not in\n{text}");
    }
    assert_eq!(text.matches("old:line").count(), 0, "{text}");
    let mut b = app();
    b.load(&text).unwrap();
    assert_eq!((a.project.recipe(), bodies(&a)), (b.project.recipe(), bodies(&b)));
    // the full file too
    let bytes = a.full_bytes();
    assert!(crate::fullfile::formula_of(&bytes).unwrap().contains("vase:make {"));
    // the setting says otherwise: as before
    assert!(a.run("set files.commands old"), "{}", a.note);
    assert!(a.project_text().contains("\nextrude height 10"));
}

#[test]
fn a_file_with_a_wrong_command_keeps_it_marked() {
    let text = "sketch:rect { from = {0, 0}, to = {5, 5} }\nbody:extrude { height = 5 }\nbody:fillet { radius = 1, edgs = {7} }\nrow:color { row = \"Part.1\", color = \"#102030\" }\n";
    let mut a = app();
    a.read_project(text).unwrap();
    assert_eq!((bodies(&a).len(), a.project.refused_lines().len()), (1, 1), "{:?}", a.project.recipe());
    assert!(a.project.refused_lines()[0].1.contains("is it edges?"), "{:?}", a.project.refused_lines());
    assert!(a.run("set files.commands luaml"), "{}", a.note);
    let again = a.project_text();
    assert!(again.contains("-- refused: body:fillet { radius = 1, edgs = {7} } --[[ line 3, column 27 ]] ## "), "{again}");
    let mut b = app();
    b.read_project(&again).unwrap();
    assert_eq!(a.project.recipe(), b.project.recipe());
    // a file that is not whole is not opened; one of a later format neither
    assert!(app().read_project("sketch:rect { from = {0, 0}, to = {5, 5} }\nbody:extrude { height = 5").unwrap_err().contains("line 2, column 14"));
    assert!(app().read_project("# CADaster project, format 4\nx:y {}").unwrap_err().contains("newer"));
}

/// every example: as many commands as before, none of the three families is carried, and what is written is read and written the same
#[test]
fn every_example_converts() {
    // (nothing is left: every command of an example has its form)
    const LATER: [&str; 0] = [];
    let commands = |t: &str| -> usize { crate::project::entries(t).iter().filter(|l| !l.starts_with('#')).map(|l| crate::pairs::commands_of(l).iter().filter(|c| !c.trim().is_empty()).count()).sum() };
    let bare = |t: &str| -> Vec<String> { t.lines().filter(|l| !l.is_empty() && !l.starts_with("--") && !l.starts_with('#')).map(String::from).collect() };
    let mut seen = 0;
    for dir in ["../../examples", "../../examples/sheets"] {
        for f in std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()).filter(|f| f.extension().is_some_and(|e| e == "cdf")) {
            let text = std::fs::read_to_string(&f).unwrap();
            let (new, left) = converted(&text);
            for (n, l) in &left {
                assert!(LATER.iter().any(|x| l.starts_with(x)), "{} line {n}: {l}", f.display());
            }
            assert_eq!(commands(&text), steps(&new).unwrap().len(), "{}", f.display());
            assert!(is_new(&new));
            assert_eq!(bare(&written(&crate::project::entries_old(&old_text(&new).unwrap()))), bare(&new), "{}", f.display());
            seen += 1;
        }
    }
    assert!(seen > 50, "{seen}");
}

/// the scripts that docs/commands.md showed before it was made from the table: every command of the program in the old form
fn shown_scripts() -> Vec<String> {
    include_str!("fixtures/commands-old.md").lines().filter(|l| l.starts_with("Example")).flat_map(|l| l.split('`').skip(1).step_by(2).map(String::from).collect::<Vec<_>>()).filter(|s| s.contains(';') && !s.starts_with(" (")).collect()
}

#[test]
fn every_script_of_the_old_reference_converts_and_makes_the_same() {
    // (what writes or reads files is only converted)
    const FILES: [&str; 11] = ["step", "stepall", "stl", "stlall", "shot", "files", "step.open", "stl.open", "picture", "save", "open"];
    let mut wrong = vec![];
    let all = shown_scripts();
    assert!(all.len() > 60, "{}", all.len());
    for s in &all {
        let (_, left) = converted(s);
        if !left.is_empty() {
            wrong.push(format!("not converted: {left:?}"));
            continue;
        }
        let kept: Vec<&str> = crate::pairs::commands_of(s).into_iter().map(str::trim).filter(|c| !c.is_empty() && !FILES.contains(&c.split_whitespace().next().unwrap_or(""))).collect();
        let (new, _) = converted(&kept.join("\n"));
        let (mut a, mut b) = (app(), app());
        // (quietly: they print every line)
        let mut refused = (vec![], vec![]);
        for l in &kept {
            // (a word of before 0.0.44 is refused with the word of now)
            // (only a word that belongs to an add-on now: `delete face` is a command of its own)
            let l = &if crate::addons::moved(l.split_whitespace().next().unwrap_or("")).is_some() { crate::pairs::migrate_run(l) } else { l.to_string() };
            let (done, said) = a.answered(|a| a.script_line(l));
            if done.is_err() || said.starts_with('!') {
                refused.0.push(format!("{l}: {said}"));
            }
        }
        b.run_commands(&new, &mut |b, l| { let (done, said) = b.answered(|b| b.script_line(l)); b.note = said; done.is_ok() && !b.note.starts_with('!') }, &mut |b, c| { if b.note.starts_with('!') { refused.1.push(format!("{c}: {}", b.note)); } true });
        if refused.0.len() != refused.1.len() || bodies(&a) != bodies(&b) || a.project.recipe().len() != b.project.recipe().len() || a.project.list() != b.project.list() {
            wrong.push(format!("{s}\n{new}\n  {refused:?}\n{}\n{}", a.project.recipe().join("; "), b.project.recipe().join("; ")));
        }
    }
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), all.len(), wrong.join("\n\n"));
}

#[test]
fn the_converter_says_what_it_carries() {
    let (new, left) = converted("# a note\nup axis z\n\nrect x 0 y 0 width 5 height 6; extrude height 5; frobnicate 7\nfillet radius 3 edge 7 radius 4\n");
    assert_eq!(new, "-- a note\nproject:up { axis = \"z\" }\n\nsketch:rect { from = {0, 0}, to = {5, 6} }\nbody:extrude { height = 5 }\nold:line { text = \"frobnicate 7\" }\nold:line { text = \"fillet radius 3 edge 7 radius 4\" }\n");
    assert_eq!(left, [(4, String::from("frobnicate 7")), (5, String::from("fillet radius 3 edge 7 radius 4"))]);
    // files, and nothing is written over
    let dir = std::env::temp_dir().join(format!("cadaster-convert-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("a.cdf"), dir.join("b.cdf"));
    std::fs::write(&a, "rect from 0 0 to 5 5\nfrobnicate 7\n").unwrap();
    let (a, b) = (a.to_str().unwrap(), b.to_str().unwrap());
    let said = crate::verbs_files::convert(a, b).unwrap();
    assert!(said.contains("2 commands") && said.contains("line 2: frobnicate 7"), "{said}");
    assert!(crate::verbs_files::convert(a, b).unwrap_err().contains("not written over") && crate::verbs_files::convert(b, a).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
