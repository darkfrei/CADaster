// the built-in ribbon set "direct": tabs and groups laid out like a direct-modeling CAD
// (docs/spec-ribbon-direct.md: the order, grouping and sizes of the owner's reference pictures;
// the pictures are our own). Big buttons for the main tools, small ones three in a column, the
// names of the groups in a strip under them, a corner box at the right end of every name that
// lists all tools of the group (not for Utilities and UI). Every button runs a CADaster action
// or command line; a function CADaster does not have yet stands there as `soon` (dimmed, a click
// says "not built yet", the tip says what it will do). Rows "More" hold the rest of a group.
// The tabs Modeling, Structure and View are in ribbon_direct_tabs.rs; this file has the
// builders, the look, the group Utilities and the tabs that keep their guess of 0.0.44 (File,
// Feature, 3D Geometry, Analysis, Applications). The rows of the core only: an add-on that is on
// puts its own tab into the set (addons/<name>/ribbon.rs, ribbon_addons.rs), the sheet-metal
// one "Sheet Metal" right after File.
pub(crate) use crate::ribbon_more::icon_or as ic;
use crate::ribbon::{registry, Captions, Entry, GroupList, SetLook, Size};

/// the look of the set: captions in a strip, room for three small rows, group corners, the
/// extra lines of the corners and the groups without a corner
pub(crate) fn look() -> SetLook {
    let groups = vec![
        GroupList { group: String::from("Utilities"), no_corner: true, ..Default::default() },
        GroupList { group: String::from("UI"), no_corner: true, ..Default::default() },
        GroupList { tab: String::from("View"), group: String::from("Screen"), no_corner: true, ..Default::default() },
        GroupList {
            tab: String::from("Modeling"),
            group: String::from("Draw"),
            menu: vec![
                ui_line("Polygon", "sketch.polygon"),
                soon_line("Slot", ic("draw.slot", "sketch.offset"), "a slot: two half circles joined by two lines"),
                ui_line("New sketch", "sketch.new"),
                soon_line("Point", "sketch.point", "a single point of the sketch"),
            ],
            ..Default::default()
        },
    ];
    let groups = groups
        .into_iter()
        .map(|g| GroupList { menu: g.menu.iter().map(|m| Entry { tab: g.tab.clone(), group: g.group.clone(), ..m.clone() }).collect(), ..g })
        .collect();
    SetLook { captions: Captions::Strip, height: None, corners: true, groups }
}

/// a row that runs one built-in action, with the label of the action
pub(crate) fn ui(out: &mut Vec<Entry>, tab: &str, group: &str, id: &str, size: Size) {
    if let Some(a) = registry().action(id) {
        ui_as(out, tab, group, id, a.label, size);
    }
}

/// a row that runs one built-in action, with a label of its own
pub(crate) fn ui_as(out: &mut Vec<Entry>, tab: &str, group: &str, id: &str, label: &str, size: Size) {
    if let Some(a) = registry().action(id) {
        out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: a.icon.into(), tip: a.tip.into(), run: format!("ui {id}"), size, ..Default::default() });
    }
}

/// a row that runs one built-in action, with a label and an icon of its own
pub(crate) fn ui_icon(out: &mut Vec<Entry>, tab: &str, group: &str, id: &str, label: &str, icon: &str, size: Size) {
    ui_as(out, tab, group, id, label, size);
    if let Some(e) = out.last_mut().filter(|e| e.run == format!("ui {id}")) {
        e.icon = icon.into();
    }
}

/// a row with a command line of its own
pub(crate) fn run(out: &mut Vec<Entry>, tab: &str, group: &str, label: &str, icon: &str, tip: &str, line: &str, size: Size) {
    out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: icon.into(), tip: tip.into(), run: line.into(), size, ..Default::default() });
}

/// a row of a function that is not built yet
pub(crate) fn soon(out: &mut Vec<Entry>, tab: &str, group: &str, label: &str, icon: &str, what: &str, size: Size) {
    out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: icon.into(), tip: format!("not built yet: {what}"), soon: true, size, ..Default::default() });
}

/// a row that only opens its list (a row "More", or a button whose own click has nothing
/// better to do than show its lines)
pub(crate) fn list_row(out: &mut Vec<Entry>, tab: &str, group: &str, label: &str, icon: &str, tip: &str, size: Size, lines: Vec<Entry>) {
    out.push(Entry { tab: tab.into(), group: group.into(), label: label.into(), icon: icon.into(), tip: tip.into(), size, ..Default::default() });
    with_menu(out, lines);
}

/// a row "... More": the rest of a group in a list
pub(crate) fn more(out: &mut Vec<Entry>, tab: &str, group: &str, lines: Vec<Entry>) {
    list_row(out, tab, group, "More", ic("common.more", "ui.dropdown"), "more tools of the group: a click opens the list", Size::Row, lines);
}

/// a line of a corner menu with a command line
pub(crate) fn line(label: &str, icon: &str, tip: &str, run: &str) -> Entry {
    Entry { label: label.into(), icon: icon.into(), tip: tip.into(), run: run.into(), size: Size::Row, ..Default::default() }
}

/// a line of a corner menu that runs one built-in action, with the picture of its own way
pub(crate) fn way_line(label: &str, id: &str, icon: &str) -> Entry {
    Entry { icon: icon.into(), ..ui_line(label, id) }
}

/// a line of a corner menu that runs one built-in action (its icon and tip)
pub(crate) fn ui_line(label: &str, id: &str) -> Entry {
    let a = registry().action(id);
    line(label, a.map_or("cube", |a| a.icon), a.map_or("", |a| a.tip), &format!("ui {id}"))
}

/// a line of a corner menu that names a way of a drawing tool: the tool, and then its tab of that name at the right
pub(crate) fn tab_line(label: &str, id: &str, tab: &str) -> Entry {
    let e = ui_line(label, id);
    Entry { run: format!("{}; click tab \"{tab}\"", e.run), ..e }
}

/// a line of a corner menu of a function that is not built yet
pub(crate) fn soon_line(label: &str, icon: &str, what: &str) -> Entry {
    Entry { label: label.into(), icon: icon.into(), tip: format!("not built yet: {what}"), soon: true, size: Size::Row, ..Default::default() }
}

/// the corner menu of the row made last; its lines stand in the tab and group of that row
pub(crate) fn with_menu(out: &mut [Entry], lines: Vec<Entry>) {
    if let Some(e) = out.last_mut() {
        e.menu = lines.into_iter().map(|l| Entry { tab: e.tab.clone(), group: e.group.clone(), ..l }).collect();
    }
}

/// the row made last stays when the ribbon shows less (level = "main")
pub(crate) fn main(out: &mut [Entry]) {
    if let Some(e) = out.last_mut() {
        e.main = true;
    }
}

pub(crate) const ASSEMBLY: &str = "a new assembly; new parts go into it until another place is chosen in the tree (macro new-assembly)";
pub(crate) const MIRROR_COPY: &str = "a copy of the selected part, mirrored in the plane XY of the world (macro mirror-copy)";

/// the group Utilities: the same at the end of every tab but View (a grid of 4 columns of 3
/// icons; the first column with menus)
pub(crate) fn utilities(o: &mut Vec<Entry>, t: &str) {
    use Size::Icon;
    let g = "Utilities";
    ui_as(o, t, g, "inspect.measure", "Measure distance", Icon);
    main(o);
    with_menu(o, vec![ui_line("Distance: an edge to a face", "inspect.measure"), soon_line("Length of an edge", ic("util.distance", "sketch.length"), "the length of the edge that is clicked"), way_line("Parts, faces, points, box", "tool.distance", "way.distances")]);
    ui_as(o, t, g, "inspect.angle", "Measure angle", Icon);
    with_menu(o, vec![ui_line("An edge, two things, corners", "inspect.angle"), line("Edge faces of a sheet", "way.angle_faces", "every edge face of the active sheet part with its angle to the main surface; those that are not exactly 90 degrees (command measure edgefaces)", "measure edgefaces")]);
    run(o, t, g, "Measure size", ic("util.size", "sketch.dimension"), "the box round the active part: from where to where it reaches, size along x, y and z (command measure box)", "measure box", Icon);
    with_menu(
        o,
        vec![
            soon_line("Radius", ic("util.size", "sketch.radius"), "the radius of a round face or edge"),
            soon_line("Area", ic("util.size", "sketch.dimension"), "the area of a face"),
            line("Volume", "way.volume", "every row with its volume and history (command list)", "list"),
            line("Mass", "way.mass", "the parts list with the mass of every part from its material (command parts)", "parts"),
        ],
    );
    ui_as(o, t, g, "sketch.select", "Select", Icon);
    ui_as(o, t, g, "edit.undo", "Undo", Icon);
    main(o);
    soon(o, t, g, "Redo", ic("util.redo", "edit.redo"), "take the last Undo back", Icon);
    ui_icon(o, t, g, "edit.delete", "Delete", ic("util.delete", "tree.error_row"), Icon);
    ui_icon(o, t, g, "rows.hide", "Hide", ic("util.hide", "view.eye_off"), Icon);
    ui_icon(o, t, g, "tool.properties", "Colour", ic("util.colour", "model.color"), Icon);
    ui_icon(o, t, g, "view.fit", "Fit", "view.fit", Icon);
    with_menu(o, vec![ui_line("Fit", "view.fit"), line("Fit all", "way.fit_all", "everything that is shown into the window, whichever part is active (command view fit all)", "view fit all")]);
    main(o);
    ui_icon(o, t, g, "sys.command_line", "Command line", ic("util.command", "sys.command"), Icon);
    ui_as(o, t, g, "look.settings", "Settings", Icon);
}

/// the rows of the set
pub(crate) fn rows() -> Vec<Entry> {
    use Size::{Large, Row};
    let mut v = vec![];
    let o = &mut v;
    // File
    let t = "File";
    ui(o, t, "Project", "file.new", Large);
    ui(o, t, "Project", "file.open", Large);
    ui(o, t, "Project", "file.open_step", Large);
    with_menu(o, vec![ui_line("Open STEP", "file.open_step"), ui_line("Mesh for reference (STL)", "tool.mesh"), way_line("Part from a closed mesh (STL)", "tool.recognise", "way.mesh_part")]);
    ui(o, t, "Project", "file.save", Large);
    ui(o, t, "Project", "file.save_as", Large);
    with_menu(o, vec![ui_line("Save as", "file.save_as"), ui_line("Save part", "file.save_part"), ui_line("Save STEP", "file.save_step"), ui_line("Save STL", "file.save_stl")]);
    ui(o, t, "Part", "file.save_part", Row);
    ui(o, t, "Part", "file.insert_part", Row);
    ui(o, t, "Export", "file.save_step", Row);
    ui(o, t, "Export", "file.save_stl", Row);
    ui(o, t, "Export", "file.save_picture", Row);
    ui(o, t, "Look", "look.theme", Row);
    ui(o, t, "Look", "look.settings", Row);
    ui(o, t, "Help", "help.whats_new", Row);
    // Modeling, Structure: the tabs of the pictures
    crate::ribbon_direct_tabs::modeling(o);
    crate::ribbon_direct_tabs::structure(o);
    // Feature (no picture yet: the guess of 0.0.44)
    let t = "Feature";
    ui(o, t, "Make", "model.extrude", Large);
    with_menu(o, vec![ui_line("Extrude", "model.extrude"), line("Draft 5 deg", "model.extrude_angle", "extrude angle 5", "extrude angle 5"), line("Twist 30 deg", "model.extrude_twist", "extrude twist 30", "extrude twist 30")]);
    ui(o, t, "Make", "model.revolve", Large);
    ui(o, t, "Edges", "model.chamfer", Row);
    ui_as(o, t, "Edges", "model.fillet", "Blend", Row);
    soon(o, t, "Edges", "Taper", "model.extrude_angle", "tilt faces by an angle", Row);
    ui(o, t, "More", "tool.shell", Row);
    ui(o, t, "More", "tool.along", Row);
    ui_as(o, t, "More", "rows.array", "Pattern", Row);
    ui_as(o, t, "More", "model.hole", "Hole", Row);
    let hole = |label: &str, icon: &str, what: &str| line(label, icon, &format!("the panel Hole: {what} (command negative hole)"), "ui model.hole");
    with_menu(o, vec![hole("Drilled", "model.hole", "a drilled hole"), hole("Countersunk", "model.countersink", "choose countersink there"), hole("Counterbored", "model.counterbore", "choose counterbore there")]);
    utilities(o, t);
    // 3D Geometry
    let t = "3D Geometry";
    ui(o, t, "Sketch", "sketch.new", Large);
    ui(o, t, "Sketch", "sketch.xy", Row);
    ui(o, t, "Sketch", "sketch.xz", Row);
    ui(o, t, "Sketch", "sketch.yz", Row);
    ui(o, t, "Sketch", "sketch.look_at", Row);
    ui(o, t, "Sketch", "sketch.section", Row);
    ui(o, t, "Plane", "plane.xy", Row);
    ui(o, t, "Plane", "plane.yz", Row);
    ui(o, t, "Plane", "plane.xz", Row);
    ui(o, t, "Combine", "combine.fuse", Row);
    ui(o, t, "Combine", "combine.cut", Row);
    ui(o, t, "Combine", "combine.common", Row);
    utilities(o, t);
    // Analysis
    let t = "Analysis";
    ui(o, t, "Inspect", "inspect.measure", Large);
    with_menu(o, vec![ui_line("An edge to a face", "inspect.measure"), way_line("Parts, faces, points, box", "tool.distance", "way.distances")]);
    ui(o, t, "Inspect", "inspect.angle", Large);
    ui(o, t, "Inspect", "view.section", Large);
    ui(o, t, "Detail", "detail.holes", Row);
    ui(o, t, "Detail", "detail.sinks", Row);
    ui(o, t, "Detail", "detail.chamfers", Row);
    utilities(o, t);
    // View: the tab of the picture
    crate::ribbon_direct_tabs::view(o);
    // Applications: the place of the add-ons (they are switched in the settings window, page
    // Ribbon, button Add-ons; an add-on that is on brings its own tab)
    let t = "Applications";
    run(o, t, "Add-ons", "Add-ons", "sys.addon", "the settings window: page Ribbon, button Add-ons switches an add-on on or off", "ui look.settings", Large);
    utilities(o, t);
    v
}
