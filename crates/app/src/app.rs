// what the person does: the mouse and the keys become text commands for the project
// (project.rs, doc.rs). paint.rs turns the state into a picture. no window here, so a
// script can do the same: `click x y`, `key l`, `shot file.ppm`
#[path = "app_regions.rs"]
mod app_regions;
#[path = "app_lean.rs"]
mod app_lean;
pub(crate) use app_lean::LeanUi;
pub(crate) use app_regions::OpenRun;
#[path = "right_menu.rs"]
pub(crate) mod right_menu;
#[path = "app_panels.rs"]
pub(crate) mod app_panels;
#[path = "app_step.rs"]
mod app_step;
use crate::doc::{short, Doc, Make, Op};
pub(crate) use crate::dropdown::Popup;
use crate::filedialog::What;
use crate::library::{self, Library};
use crate::model::{Frame, How, Sheet, WORLD};
use crate::project::{self, Kind, Project};
use crate::settings::Settings;
use crate::soft;
use crate::view::View;

#[derive(Clone, Copy, PartialEq)]
pub enum Mode {
    Sketch,
    Model,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Tool {
    Select,
    Line,
    Rect,
    Circle,
    /// a regular polygon
    Hex,
    /// a smooth curve through points (curve_tool.rs)
    Spline,
    /// distance from an edge to a face (3d mode)
    Measure,
    /// the angle between two things (3d mode, measure.rs)
    MeasureAngle,
    /// moves the selected parts along the arrows (3d mode)
    Move,
    /// helper lines: parallel to a line, square to it, at an angle to it
    Parallel,
    Square,
    Angle,
    /// a named point of the sketch (`mark`)
    Mark,
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Sel {
    None,
    Line(usize),
    Circle(usize),
    /// a corner: the start or the end (true) of a line
    End(usize, bool),
    /// the set size of a line, of a circle
    Size(usize),
    Dia(usize),
}

/// what a pressed mouse button is doing
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Drag {
    None,
    Turn,
    Pan,
}

/// the open extrude panel: the height and kind that are being tried
#[derive(Clone, Copy)]
pub(crate) struct Pull {
    pub h: f64,
    pub op: Op,
    pub how: How,
    pub angle: f64,
    /// Pull: [twist in degrees, 0]; Turn: [pitch, turns] of a helix, turns 0: a plain turn
    pub screw: [f64; 2],
    /// the sheet that is being tried (the sheet panel)
    pub sheet: Option<Sheet>,
    /// the arrow is being dragged
    pub drag: bool,
}

/// what a menu belongs to
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum On {
    Root,
    Node(usize),
    /// a face of a body: the node of its part and one of its triangles
    Face(usize, usize),
    /// a folder of equal parts, or a body: all its rows
    Rows(crate::tree_view::Line),
    /// what is picked in the open sketch (piece_tool.rs)
    Pieces,
}

/// the narrowest tree: the eye, the picture of a row and the first letters of its name
#[allow(dead_code)]
pub(crate) const TREE_LEAST: f64 = crate::gui_numbers::default::window::tree_least;

pub struct App {
    pub project: Project,
    pub set: Settings,
    pub(crate) view: View,
    pub mode: Mode,
    pub(crate) tool: Tool,
    /// points of the shape that is being drawn
    pub(crate) pending: Vec<[f64; 2]>,
    /// the spline that is being drawn: the lines its two ends go on from without a corner (curve_tool.rs)
    pub(crate) curve_ends: [Option<usize>; 2],
    /// what was typed for the shape that is being drawn (drawing.rs)
    pub(crate) draw: crate::drawing::Drawing,
    /// the modes of the drawing tools and the arcs of the line that is drawn (drawing.rs)
    pub(crate) way: crate::drawing::Way,
    /// the command line at the bottom of the window (command_line.rs)
    pub(crate) cline: crate::command_line::CommandLine,
    pub(crate) sel: Sel,
    /// lines and circles added to the selection with Shift (the selection is `sel` and these)
    pub(crate) sel_more: Vec<Sel>,
    /// drawing mode: what the next drawn lines, rectangles, circles ... are auxiliary
    /// (`aux mode on|off`; a switch of the program, not a step of the model: never logged)
    pub(crate) aux_mode: bool,
    /// the direction of the line a helper line refers to
    pub(crate) base: Option<[f64; 2]>,
    /// is the grid shown, does the mouse snap
    pub(crate) grid: bool,
    pub(crate) snapping: bool,
    /// the key that switches snap off for a moment is held
    pub hold: bool,
    /// the number the person is typing
    pub(crate) typed: String,
    pub note: String,
    /// the lines of scripts that were refused, with the reason; what is done about them (None: the setting run.refused); is this a run
    /// of `--run` (answers.rs)
    pub(crate) refused: Vec<String>,
    pub(crate) refusals: Option<crate::answers::Refused>,
    /// the values `--param` gives to parameters in this run (params.rs)
    pub(crate) params: Vec<(String, crate::luaml::Node)>,
    pub(crate) scripts_stop: bool,
    pub(crate) mouse: (f64, f64),
    /// the tip of the ribbon is gone until the mouse leaves this button (a click or a key)
    pub(crate) tip_off: Option<(i64, i64)>,
    /// where the middle button went down, until it is let go
    middle: Option<(f64, f64)>,
    pub(crate) drag: Drag,
    /// where the left button went down in the drawing area, and has it moved far since
    pub(crate) click: Option<(f64, f64)>,
    pub(crate) far: bool,
    /// ctrl and shift are held
    pub ctrl: bool,
    /// the chosen faces and the frame that is being drawn (deleting.rs)
    pub(crate) chosen: crate::deleting::Chosen,
    /// the menu of tools of a right click (right_menu.rs), and whether the list shown is its More
    pub(crate) tools_menu: Option<right_menu::ToolMenu>,
    pub(crate) menu_rest: Vec<right_menu::Button>,
    /// what the mouse moves of the selection, and the arrow under it (moving.rs)
    pub(crate) hand: crate::moving::Hand,
    pub shift: bool,
    /// the face under the mouse (node, triangle) and the edge under it (node, edge)
    pub(crate) hover: Option<(usize, usize)>,
    pub(crate) hover_edge: Option<(usize, usize)>,
    /// measuring: the row and the edge that were clicked and the point taken from it, then the finished measure (from, to, mm)
    pub(crate) measure_from: Option<(usize, usize, [f64; 3])>,
    pub(crate) measured: Option<([f64; 3], [f64; 3], f64)>,
    /// the script that was run last (code.rs, code_files.rs)
    pub(crate) code: crate::code::Shared,
    /// the tool Angle: what was clicked, the angle that is drawn (measure.rs)
    pub(crate) angles: crate::measure::Angles,
    /// the open tool panel (panels.rs): at most one
    pub(crate) panel: crate::panels::Slot,
    /// the exact height while the arrow is dragged
    pull_raw: Option<f64>,
    /// the open tab of the ribbon
    pub(crate) tab: usize,
    /// a row of the tree under the pressed mouse: the node, where it was pressed, is it dragged
    pub(crate) grab: Option<(usize, f64, bool)>,
    /// the open menu of a row: the node and the top left corner
    pub(crate) menu: Option<(On, f64, f64)>,
    /// the node that is being renamed and the new name so far
    pub(crate) naming: Option<(usize, String)>,
    /// the selected node (clicked in the tree or in the picture); not the same as the
    /// active part, which is the one that is being edited
    pub(crate) picked: Option<usize>,
    /// the bodies are shown cut open by the plane of a sketch
    pub(crate) section: bool,
    /// the sketch the section goes by (row and name; None: the plane XY), and the side of its
    /// normal that is taken away (1, -1; None: always the one towards the viewer): section.rs
    pub(crate) section_by: Option<(usize, String)>,
    pub(crate) section_side: Option<f64>,
    /// the line or circle of the open sketch under the mouse
    pub(crate) hover_sel: Sel,
    /// all rows that are selected (Ctrl+click adds one); picked is the last of them
    pub(crate) picks: Vec<usize>,
    /// a command of a script is running (first_use.rs)
    pub(crate) scripted: bool,
    /// the tool Move: the handle that is dragged, what was done since it was opened (move_tool.rs)
    pub(crate) mv: crate::move_tool::MoveTool,
    /// the border of the tree is dragged: how far from it the mouse took it
    pub(crate) tree_drag: Option<f64>,
    /// how far the tree is slid: to the left and up, in pixels
    pub(crate) tree_scroll: (f64, f64),
    /// the lines of the tree the person folded (false) or unfolded (true), by tree_view.rs fold_key
    pub(crate) tree_open: std::collections::HashMap<String, bool>,
    /// the view was fitted to the window once (an empty project is fitted when the window
    /// first gets its size)
    fitted: bool,
    /// a list to choose from is open (files, materials, thicknesses, where a new sketch goes)
    pub(crate) popup: Option<Popup>,
    /// the lines of the corner menu of a ribbon button that is open (the list "ribbon_menu")
    pub(crate) ribbon_menu: Vec<crate::ribbon::Entry>,
    /// how far the tab strip is scrolled to the left (pixels; when the tabs do not fit)
    pub(crate) tab_scroll: f64,
    /// the ribbon is folded and the buttons of a tab are shown over the view for a moment
    pub(crate) ribbon_pop: bool,
    /// the view before the last view command (view last)
    pub(crate) view_before: Option<crate::view::View>,
    /// the open extrude works on a sketch on its own: it will give new parts (direct
    /// modeling); and the names of the selected sketches it pulls besides
    pub(crate) pull_free: bool,
    pub(crate) pull_rows: Vec<String>,
    /// a text is being typed for something (the name of a file): what for, and the text
    pub(crate) asking: Option<(&'static str, String)>,
    /// a click or a key of the person is being worked on, in a window on a system that has file
    /// windows (filedialog.rs): only then one may open
    pub(crate) file_windows: bool,
    /// the file window that opens when this event is over
    pub(crate) file_window: Option<crate::filedialog::What>,
    /// the name the project was saved under or opened from in this run
    pub(crate) project_name: Option<String>,
    /// the unfolding animation and the rows shown flat (addons/sheet/unfold_play.rs)
    /// the meshes that are drawn (screen.rs)
    pub(crate) screen: crate::screen::Screen,
    /// the nets of triangles over the bodies (mesh_lines.rs)
    pub(crate) mesh_nets: crate::mesh_lines::Nets,
    pub(crate) unfold: crate::addons::sheet::unfold_play::Play,
    /// the material the sheet panel works with
    pub(crate) sheet_material: String,
    /// a large STEP file waits for the answer whether it is opened
    pub(crate) step_big: Option<std::path::PathBuf>,
    /// a project file that waits for the answer: added, or in place of the open one (files.open_into = ask)
    pub(crate) open_which: Option<(std::path::PathBuf, String)>,
    /// the words of the tool Open STEP that go with the next file (`as part`, `name ...`)
    pub(crate) step_words: String,
    /// a line or circle of the sketch is being dragged: what, and where the drag began
    pub(crate) carry: Option<(Sel, [f64; 2])>,
    /// the file the log goes to; None: no log
    pub log: Option<std::path::PathBuf>,
    /// the sheet thicknesses and their bending numbers
    pub lib: Library,
    /// the native project file: written after every command, read at the start; None: no file
    pub home: Option<std::path::PathBuf>,
    /// the copy of the working project with its bodies (home_copy.rs)
    pub(crate) copy: crate::home_copy::State,
    /// a project is built beside the window: until it is there only the view may be changed (building.rs)
    pub(crate) building: Option<Box<crate::building::Building>>,
    /// this program has a window: a file whose commands must be run is built beside it
    pub(crate) builds_beside: bool,
    /// the whole proof of changed parts, in a thread behind the window (behind.rs)
    pub(crate) behind: crate::behind::Behind,
    /// this is the program that builds, in a thread: who watches it
    pub(crate) watch: Option<std::sync::Arc<crate::building::Watch>>,
    /// commands of files that were run in this program so far
    pub(crate) replayed: usize,
    /// the day of the first start and, in tests, today (about.rs)
    pub(crate) clock: crate::about::Clock,
    started: std::time::Instant,
    /// the selected face: the node of its part and one of its triangles
    pub(crate) face: Option<(usize, usize)>,
    pub size: (usize, usize),
    /// how the picture is painted, shown in the corner
    pub painter: String,
    /// the settings window (settings_window.rs)
    pub(crate) swin: crate::settings_window::SWin,
    /// the ribbon: its rows (a set file of settings/ribbons) and the buttons built from them (ribbon.rs)
    pub(crate) ribbon: crate::ribbon::State,
    /// what the tool panels share: header, help, field, table lists (panel_head.rs)
    pub(crate) pui: crate::panel_head::PanelUi,
    /// parts of a notch of the wheel over the tab strip that did not make a whole one yet (ribbon_strip.rs)
    pub(crate) tab_wheel: f64,
    /// a notice in the middle of the view until the next click or key (mends.rs); empty: none
    pub(crate) notice: String,
}

/// the name of a row as the name of a file: letters a-z, digits, - and _
pub(crate) fn plain_file_name(name: &str) -> String {
    name.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect()
}

pub(crate) fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

impl App {
    pub fn new(set: Settings) -> App {
        let mut a = App {
            project: Project::new(),
            view: View::front(),
            mode: Mode::Sketch,
            tool: if set.s("sketch.tool_at_start") == "rect" { Tool::Rect } else { Tool::Select },
            pending: vec![],
            curve_ends: [None; 2],
            draw: Default::default(),
            way: Default::default(),
            cline: Default::default(),
            sel: Sel::None,
            sel_more: vec![],
            aux_mode: false,
            base: None,
            grid: set.n("sketch.show_grid") != 0.0,
            snapping: set.n("sketch.snap") != 0.0,
            hold: false,
            typed: String::new(),
            note: String::new(), refused: vec![], refusals: None, params: vec![], scripts_stop: false,
            mouse: (0.0, 0.0),
            tip_off: None,
            drag: Drag::None,
            click: None,
            far: false,
            ctrl: false,
            chosen: Default::default(),
            tools_menu: None,
            menu_rest: vec![],
            hand: Default::default(),
            shift: false,
            hover: None,
            hover_edge: None,
            measure_from: None,
            measured: None,
            code: Default::default(),
            angles: Default::default(),
            panel: Default::default(),
            pull_raw: None,
            tab: 0,
            grab: None,
            menu: None,
            naming: None,
            middle: None,
            copy: Default::default(),
            building: None,
            builds_beside: false,
            behind: Default::default(),
            watch: None,
            replayed: 0,
            picked: None,
            section: false,
            section_by: None,
            section_side: None,
            hover_sel: Sel::None,
            scripted: false,
            picks: vec![],
            mv: Default::default(),
            tree_drag: None,
            tree_scroll: (0.0, 0.0),
            tree_open: Default::default(),
            fitted: false,
            popup: None,
            ribbon_menu: vec![],
            tab_scroll: 0.0,
            ribbon_pop: false,
            view_before: None,
            pull_free: false,
            pull_rows: vec![],
            asking: None,
            file_windows: false,
            file_window: None,
            project_name: None,
            unfold: Default::default(),
            screen: Default::default(),
            mesh_nets: Default::default(),
            pui: Default::default(),
            tab_wheel: 0.0,
            notice: String::new(),
            sheet_material: String::new(),
            step_big: None,
            open_which: None,
            step_words: String::new(),
            carry: None,
            log: None,
            lib: Library::defaults(),
            home: None,
            clock: Default::default(),
            started: std::time::Instant::now(),
            face: None,
            size: (set.n("window.width") as usize, set.n("window.height") as usize),
            painter: String::from("processor"),
            swin: Default::default(),
            ribbon: Default::default(),
            set,
        };
        // the set of view.ribbon with the tabs of the add-ons that are on (built-in rows: this
        // run reads no files yet; main.rs and the script word files read them)
        crate::ribbon_sets::load_files(&mut a);
        a.project.height = a.set.n("model.default_height_mm");
        a.project.quality = [a.set.n("model.chord_part_of_size"), a.set.n("model.chord_min_mm")];
        a.project.fillet_tolerance = a.set.fillet_tolerance();
        a.project.detail = crate::doc::Detail { holes: a.set.n("detail.holes") != 0.0, sinks: a.set.n("detail.countersinks") != 0.0, chamfer: a.set.n("detail.hole_chamfer_mm").max(0.0) };
        a.view.span = a.set.n("view.span_mm");
        a.view.shift = [a.tree_w() / 2.0, a.bar_h() / 2.0];
        a.corner();
        if let Some(p) = a.set.problem.clone() {
            a.note = format!("! {p}");
        }
        a
    }

    pub(crate) fn doc(&self) -> &Doc {
        self.project.doc()
    }

    /// the active part, whether a sketch is open or not
    pub(crate) fn part_doc(&self) -> &Doc {
        self.project.part_doc()
    }

    /// the open sketch; with none open an empty one
    pub(crate) fn sketch_doc(&self) -> &Doc {
        self.project.sketch_doc()
    }

    /// the tab that is shown: in a sketch always the Sketch tab; with the bodies never
    pub(crate) fn tab_now(&self) -> usize {
        // sketch and bodies are worked on side by side: the tab only chooses the tools
        self.tab.min(self.ribbon.layout.tabs.len().saturating_sub(1))
    }

    /// the folder of the program: settings, libraries, projects and parts lie beside it
    pub(crate) fn folder(&self) -> std::path::PathBuf {
        std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())).unwrap_or_default()
    }

    /// the colour a part is drawn in: its own, else its material's, else the one of the file
    /// it was read from, else the colour of the palette that belongs to the part (an instance
    /// is the same part, so the same colour). Never by the place in a list
    pub(crate) fn color_of(&self, node: usize) -> u32 {
        crate::step_paint::body_colour(&self.project, node, &self.lib, &self.set).unwrap_or_else(|| {
            let palette = self.set.part_color(self.project.doc_at(node).and_then(|d| d.tint).unwrap_or(0));
            crate::step_paint::shaded(palette, if self.set.s("parts.shades").trim() == "off" { 0 } else { self.project.shade_of(node) })
        })
    }

    // the project knows the density of every material of the library: `list` and `parts` say the mass
    fn tell_densities(&mut self) {
        self.project.densities = self.lib.materials.iter().chain(&self.lib.materials_off).map(|m| (m.name.clone(), m.density)).collect();
    }

    /// the words (material, colour ...) of the active part
    fn part_words(&self) -> crate::project::Words {
        if self.project.has_part() { self.project.words_of(self.project.part) } else { Default::default() }
    }

    /// the mass of a part in grams, when it has a material and a body
    pub(crate) fn mass_of(&self, node: usize) -> Option<(f64, String)> {
        let words = self.project.words_of(node);
        let density = words.density.or_else(|| self.lib.material(words.material.as_ref()?).map(|m| m.density))?;
        Some((self.project.doc_at(node)?.part.as_ref()?.volume / 1000.0 * density, words.text())).filter(|g| g.0.is_finite())
    }

    // the files of a folder beside the program with one of these endings, by name
    pub(crate) fn files_in(&self, folder: &str, endings: &[&str]) -> Vec<String> {
        let mut out: Vec<String> = std::fs::read_dir(crate::places::named(&self.folder(), folder)).map_or(vec![], |d| d.filter_map(|e| e.ok()).filter_map(|e| e.file_name().into_string().ok()).filter(|n| endings.iter().any(|e| n.ends_with(e))).collect());
        out.sort();
        out
    }

    /// a row of a table list was chosen: the WHOLE row, every column with its name; the list
    /// decides which field takes which column
    pub(crate) fn popup_row(&mut self, kind: &'static str, page: &str, row: Vec<(String, String)>) {
        let said: Vec<String> = row.iter().filter(|r| !r.1.is_empty()).map(|r| format!("{}={}", r.0.replace(' ', "_"), r.1)).collect();
        self.record(&format!("  list {kind} ({page}): {}", said.join(" ")));
        match kind {
            "flange_preset" => self.flange_pick_preset(&row),
            "thickness" => self.sheet_pick_row(&row),
            "look_preset" | "look_accent" => self.look_pick(kind, &row),
            // the sizes of a library of standard parts
            _ if self.fast_pick(kind, &row) => {}
            _ if crate::addons::picked(self, kind, &row) => {}
            // a list nobody listens to: the row is only said
            _ => self.note = format!("{kind}: {}", said.join(" ")),
        }
    }

    // what was chosen from a list
    pub(crate) fn popup_do(&mut self, kind: &'static str, item: &str) {
        self.record(&format!("  list {kind}: {item}"));
        match kind {
            "ribbon_menu" => {
                let lines = std::mem::take(&mut self.ribbon_menu);
                if let Some(line) = lines.iter().find(|l| crate::ribbon::menu_item(l) == item) {
                    self.ribbon_pop = false;
                    crate::ribbon::run_line(self, line);
                }
            }
            "open" => {
                let (folder, name) = item.split_once(": ").unwrap_or(("projects", item));
                self.open_project_file(&crate::places::named(&self.folder(), folder).join(name), name);
            }
            "insert" => self.insert_part_file(&crate::places::parts(&self.folder()).join(item), item),
            "step_open" => self.step_chosen(item),
            "step_big" => self.step_answer(item),
            "stl_open" => self.mesh_chosen(item),
            "stl_part" => self.mesh_part_chosen(item),
            "open_into" => self.open_answer(item),
            "sketch" => self.new_sketch(item),
            "material" => {
                if self.pull().is_some_and(|p| p.how == How::Sheet) {
                    // the sheet panel: the material and its first thickness that fits
                    self.sheet_material = item.to_string();
                    if let Some(p) = self.pull() {
                        let all = self.lib.thicknesses(item);
                        let old = p.sheet.map_or(0.0, |s| s.t);
                        let t = all.iter().copied().find(|t| (*t - old).abs() < 1e-9).or(all.first().copied()).unwrap_or(old.max(1.0));
                        let flip = p.sheet.is_some_and(|s| s.flip);
                        self.pull_try(Pull { sheet: Some(self.sheet_of(t, flip)), ..p });
                    }
                } else {
                    let rows: Vec<usize> = if self.picks.is_empty() { self.picked.into_iter().chain(Some(self.project.part)).take(1).collect() } else { self.picks.clone() };
                    let word = if item == "(no material)" { "off" } else { item };
                    let count = self.project.nodes.len();
                    // one line for all: the rows that are named together stay one part
                    let row: Vec<String> = rows.into_iter().filter(|i| *i < count).map(|i| self.project.name_of(i)).collect();
                    if !row.is_empty() {
                        let row = row.join(" ");
                        self.run(&if word == "off" { format!("material off row {row}") } else { format!("material name \"{word}\" row {row}") });
                    }
                }
            }
            "mirror" => {
                // the selected part, else the active one
                let row = self.picked.filter(|i| matches!(self.project.nodes[*i].kind, Kind::Part(_))).map(|i| format!(" row {}", self.project.name_of(i))).unwrap_or_default();
                let word = match item {
                    i if i.contains("XY") => "xy",
                    i if i.contains("XZ") => "xz",
                    i if i.contains("YZ") => "yz",
                    _ => "off",
                };
                self.run(&if word == "off" { format!("mirror off{row}") } else { format!("mirror plane {word}{row}") });
            }
            "thickness" => {
                if let (Some(p), Ok(t)) = (self.pull(), item.trim_end_matches(" mm").parse::<f64>()) {
                    let flip = p.sheet.is_some_and(|s| s.flip);
                    self.pull_try(Pull { sheet: Some(self.sheet_of(t, flip)), ..p });
                }
            }
            k if k.starts_with("flange_") => self.flange_pick(k, item),
            "ribbon" => {
                self.run(&format!("ribbon set {item}"));
            }
            // the list of the add-ons (settings window, page Ribbon): a line switches its add-on
            "addons" => {
                if let Some((name, state)) = item.split_once(": ") {
                    let to = if state.starts_with("on") { "off" } else { "on" };
                    self.run(&format!("set addons.{name} {to}"));
                }
            }
            _ if self.more_picked(kind, item) => {}
            _ => {
                crate::addons::picked(self, kind, &[(String::from("item"), item.to_string())]);
            }
        }
    }

    /// a project file or an example becomes the working project; when it is none, the open project
    /// stays as it was. Into a project that is not empty it is added; with files.open_into = ask a list asks first
    pub(crate) fn open_project_file(&mut self, path: &std::path::Path, name: &str) {
        if self.set.s("files.open_into") == "ask" && !self.project.nodes.is_empty() {
            self.open_which = Some((path.to_path_buf(), name.to_string()));
            self.note = format!("{name}: the open project is not empty");
            self.popup_open("open_into", vec![format!("Add {name} to the open project"), format!("Open {name} in its place"), String::from("Do not open it")]);
            return;
        }
        self.open_file(path, name);
    }

    fn open_answer(&mut self, item: &str) {
        match self.open_which.take() {
            Some((path, name)) if item.starts_with("Add ") => self.open_beside(&path, &name),
            Some((path, name)) if item.starts_with("Open ") => self.open_in_place(&path, &name),
            _ => {
                self.note = String::from("not opened");
                true
            }
        };
    }

    /// a saved part comes in as a new part
    pub(crate) fn insert_part_file(&mut self, path: &std::path::Path, item: &str) {
        match std::fs::read_to_string(path) {
            Ok(text) => {
                // in quotes (the name may have blanks), in letters a command can hold
                let name = crate::stepin::ascii(item.trim_end_matches(".cadaster-part"));
                if self.run(&format!("part name \"{name}\"")) {
                    // the part is made from its history: no sketch objects come with it
                    let lines: Vec<String> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| format!("history {l}")).collect();
                    // a file that is read, not typed: an add-on that is off does not matter
                    let bad = lines.iter().find(|l| !self.run_quiet(l)).cloned();
                    self.keep();
                    self.mode = Mode::Model;
                    self.tool(Tool::Select);
                    self.note = match bad {
                        Some(l) => format!("! {item}: stopped at \"{l}\": {}", self.note.trim_start_matches("! ")),
                        None => format!("{item} inserted as a new part: {} lines of its history", lines.len()),
                    };
                }
            }
            Err(e) => self.note = format!("! {item}: {e}"),
        }
    }

    // a new sketch: on a plane of the world, on the selected face, or through the axis of the
    // selected cylinder
    fn new_sketch(&mut self, where_: &str) {
        if let Some(word) = ["xy", "xz", "yz"].into_iter().find(|p| where_.contains(&format!("plane {}", p.to_uppercase()))) {
            if self.run(&self.sketch_line(&format!("sketch {word}"))) {
                self.sketch_begun(Tool::Rect);
                let f = self.sketch_frame();
                self.view.look_at(&f);
                // the plane that was made is seen whole, also beside bodies
                let [below, above, margin, part] = self.plane_numbers();
                let b = self.sketch_doc().plane_box(below, above, margin, part);
                self.view.fit(f.at((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0, 0.0), (b[2] - b[0]).hypot(b[3] - b[1]) / 2.0, self.set.n("view.fit_part_of_window"), self.limits());
            }
        } else if where_.starts_with("On the selected face") {
            self.sketch_on_face();
        } else if where_.starts_with("Add to") {
            self.step_on_face(Op::Add);
        } else if where_.starts_with("Cut into") {
            self.step_on_face(Op::Cut);
        } else {
            self.section_on_axis();
        }
    }

    // a sketch was made: it is the selected row, and the tool draws in it
    fn sketch_begun(&mut self, tool: Tool) {
        self.forget();
        self.picked = Some(self.project.at());
        self.mode = Mode::Sketch;
        self.tool(tool);
    }

    /// the room the ribbon takes at the top of the window: its height, or only the tab strip
    /// when it is folded away (the view, the tree and the panels start under it)
    pub(crate) fn bar_h(&self) -> f64 {
        match self.ribbon_folded() {
            true => self.set.n("layout.tabs_height"),
            false => self.full_bar_h(),
        }
    }

    /// the height of the ribbon with its buttons: the shown set may ask for its own
    pub(crate) fn full_bar_h(&self) -> f64 {
        self.ribbon.look.height.unwrap_or_else(|| self.set.n("layout.ribbon_height"))
    }

    /// the height of the ribbon as it is drawn now: folded, only the tabs, unless a tab is
    /// shown over the view
    pub(crate) fn ribbon_drawn_h(&self) -> f64 {
        if self.ribbon_pop { self.full_bar_h() } else { self.bar_h() }
    }

    pub(crate) fn tree_w(&self) -> f64 {
        if self.set.s("view.tree_hidden") == "on" {
            return 0.0;
        }
        self.set.n("layout.tree_width").clamp(gn!(window.tree_least), self.tree_most())
    }

    // half of the window (a small window may have the tree of the default width)
    fn tree_most(&self) -> f64 {
        (self.size.0 as f64 / 2.0).max(250.0)
    }

    /// the border between the tree and the view: a strip of 5 pixels
    pub(crate) fn on_tree_edge(&self, sx: f64, sy: f64) -> bool {
        let tree = self.tree_w();
        tree > 0.0 && sy >= self.ribbon_drawn_h() && sx >= tree - 3.0 && sx < tree + 2.0
    }

    // the tree gets this width at once; the picture keeps its place in what is left for the view
    fn tree_wide(&mut self, wide: f64) {
        let was = self.tree_w();
        let wide = wide.clamp(gn!(window.tree_least), self.tree_most()).round();
        self.set.put_quiet("layout.tree_width", &wide.to_string());
        self.view.shift[0] += (self.tree_w() - was) / 2.0;
    }

    // the width goes into the settings of the person
    fn tree_keep(&mut self) {
        let wide = self.set.s("layout.tree_width").to_string();
        self.popup_store("layout.tree_width", &wide);
        self.note = format!("the tree is {wide} pixels wide (double click its border: 250 again)");
    }

    pub(crate) fn row_h(&self) -> f64 {
        self.set.n("layout.row_height")
    }

    pub(crate) fn limits(&self) -> (f64, f64) {
        (self.set.n("view.zoom_min"), self.set.n("view.zoom_max"))
    }

    pub(crate) fn corner(&mut self) {
        self.view.turn = self.direction("front");
        self.view.drag(self.set.n("view.corner_turn_degrees").to_radians(), self.set.n("view.corner_tip_degrees").to_radians());
    }

    /// the corner view with Y up, whatever axis of the project points up: the tests that click at places of the screen
    #[cfg(test)]
    pub(crate) fn corner_y(&mut self) {
        let up = std::mem::replace(&mut self.project.up, 'y');
        self.corner();
        self.project.up = up;
    }

    /// the up axis was changed (from `was`): a view that still is the corner view of before is the one of now
    pub(crate) fn corner_follows(&mut self, was: char) {
        let up = std::mem::replace(&mut self.project.up, was);
        let turn = self.view.turn;
        self.corner();
        let corner = (0..3).all(|r| (0..3).all(|k| (self.view.turn[r][k] - turn[r][k]).abs() < num!(angle.parallel.model)));
        self.project.up = up;
        match corner {
            true => self.corner(),
            false => self.view.turn = turn,
        }
    }

    /// the window has this size now
    pub fn sized(&mut self, w: usize, h: usize) {
        let tree = self.tree_w();
        self.size = (w, h);
        self.view.shift[0] += (self.tree_w() - tree) / 2.0;
        if !self.fitted {
            self.fit();
        }
    }

    pub(crate) fn fit(&mut self) {
        self.fitted = true;
        let (middle, reach) = match &self.part_doc().part {
            Some(p) => self.step_reach().unwrap_or((p.middle, p.reach)),
            None if self.mesh_reach().is_some() && self.sketch_doc().nothing_drawn() => self.mesh_reach().unwrap_or(([0.0; 3], 1.0)),
            None => {
                // no body yet: the shown piece of the sketch plane fills the window
                let [below, above, margin, part] = self.plane_numbers();
                let b = self.sketch_doc().plane_box(below, above, margin, part);
                let f = self.sketch_frame();
                (f.at((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0, 0.0), (b[2] - b[0]).hypot(b[3] - b[1]) / 2.0)
            }
        };
        self.view.fit(middle, reach, self.set.n("view.fit_part_of_window"), self.limits());
    }

    pub(crate) fn plane_half(&self) -> f64 {
        let [b, t, m, p] = self.plane_numbers();
        self.sketch_doc().plane_half(b, t, m, p)
    }

    // the settings of the shown piece of a plane: below 0, above 0, margin, part of the size
    pub(crate) fn plane_numbers(&self) -> [f64; 4] {
        [self.set.n("sketch.plane_below_zero_mm"), self.set.n("sketch.plane_above_zero_mm"), self.set.n("sketch.plane_margin_mm"), self.set.n("sketch.plane_margin_part")]
    }

    /// one command for the project; the answer goes to the note line
    /// one line into cadaster-log.txt (when the program writes a log): what was done, in
    /// which mode, and what the program answered
    pub fn record(&mut self, what: &str) {
        use std::io::Write;
        let Some(path) = &self.log else { return };
        let mode = if self.mode == Mode::Sketch { "sketch" } else { "3d" };
        let line = format!("{:8.2}s  {what}   [{mode}, {:?}, at: {}]  {}\n", self.started.elapsed().as_secs_f64(), self.tool, self.doc().name, self.note);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = f.write_all(line.as_bytes());
        }
    }

    pub fn run(&mut self, cmd: &str) -> bool {
        if crate::building::busy(self) {
            return false;
        }
        if crate::verbs_files::is_new(cmd) && !crate::verbs_files::is_param(cmd) {
            return self.run_new(cmd);
        }
        // a command of an add-on that is switched off is refused (a project that is read
        // again does not come here: App::load runs its lines with run_quiet)
        if let Some(line) = crate::addons::refused(self, cmd) {
            self.note = line;
            return false;
        }
        if let Some(ok) = crate::behind::command(self, cmd) {
            return ok;
        }
        // ui <id> and macro <name> are commands of the interface: not model, not logged
        if let Some(ok) = crate::macros::interface_command(self, cmd) {
            return ok;
        }
        // the body an open panel works on goes away with an undo: the panel is cancelled first
        if cmd.split_whitespace().next() == Some("undo") {
            crate::panels::leave_bodies(self);
            if let Some(ok) = self.undo_params().filter(|_| cmd.trim() == "undo") {
                return ok;
            }
        }
        // the selection decides on which part a fillet, a chamfer or a deleted face goes (through_panel.rs)
        if let Err(e) = self.work_on_chosen(cmd) {
            self.note = format!("! {e}");
            return false;
        }
        let names = crate::addons::sheet::unfold_play::before(self);
        let rows = self.project.nodes.len();
        let was = self.before_command();
        let ok = self.run_quiet(cmd);
        self.after_command(was);
        self.section_follow(rows);
        crate::addons::sheet::unfold_play::after(self, cmd, ok, &names);
        self.record(&format!("  command: {}", crate::verbs_files::said(cmd, &self.set)));
        if ok {
            crate::panels::ran(self, cmd);
            self.keep();
        }
        ok
    }

    /// the first line of a native project file; the number grows when the commands change
    /// their meaning. Lines starting with # are notes. Every other line is one command.
    pub const FILE_HEAD: &'static str = "# CADaster project, format 2";

    /// the text of a project file: the head, every command, the view state as notes
    pub(crate) fn project_text(&self) -> String {
        match crate::verbs_files::writes_new(&self.set) {
            true => self.project_text_new(),
            false => self.project_text_old(),
        }
    }

    /// the same in name value pairs (setting files.commands = old)
    pub(crate) fn project_text_old(&self) -> String {
        format!("{}\n{}{}{}\n{}", Self::FILE_HEAD, crate::about::head(&self.clock), crate::built_with::head(&self.project), self.project.recipe().join("\n"), crate::addons::sheet::unfold_play::notes(self))
    }

    // writes the project file: the head and every command that made the project
    pub(crate) fn keep(&mut self) {
        crate::home_copy::changed(self);
        self.copy.source = None;
        let Some(path) = &self.home else { return };
        let text = self.project_text();
        if let Err(e) = crate::keeping::write(path, text) {
            self.note = format!("{}   ! the project file was not written, the one before is as it was: {e}", self.note);
        }
    }

    /// reads a project into the empty one, and an error when a line of it is refused (tests; what
    /// was read stays, the refused lines too)
    #[cfg(test)]
    pub fn load(&mut self, text: &str) -> Result<usize, String> {
        let n = self.read_project(text)?;
        match (self.project.refused_now(), self.project.refused_lines().first()) {
            (0, _) | (_, None) => Ok(n),
            (_, Some((line, why))) => Err(format!("line \"{line}\": {why}")),
        }
    }

    /// reads a project file into the empty project: its commands are run again. A line that is
    /// refused is kept with a mark and the reading goes on (project_held.rs). The number of lines
    /// that were run
    pub(crate) fn read_project(&mut self, text: &str) -> Result<usize, String> {
        // (code: it is run, code_files.rs)
        if crate::code::is_text(text) {
            return self.code_read(text);
        }
        if let Some(why) = crate::keeping::unreadable(text) {
            return Err(why);
        }
        // a STEP copy that is gone does not stop the reading (Project::again)
        self.project.replaying = true;
        // (what the parameters are set to counts from the first command; what the command line says goes before it)
        let ahead = std::mem::take(&mut self.project.hands.params.ahead);
        let mut sets = crate::verbs_files::sets_in(text);
        sets.retain(|s| !ahead.iter().any(|a| a.0.eq_ignore_ascii_case(&s.0)));
        self.project.hands.params.ahead = [ahead, sets].concat();
        let n = self.read_lines(text);
        self.project.replaying = false;
        self.after_reading(text);
        Ok(n)
    }

    /// a project was read, whichever way: the notes in its text, the bodies are shown, the view fits
    pub(crate) fn after_reading(&mut self, text: &str) {
        crate::addons::sheet::unfold_play::read_notes(self, text);
        if self.project.nodes.iter().any(|n| matches!(&n.kind, Kind::Part(d) if d.part.is_some())) {
            self.mode = Mode::Model;
            self.tool(Tool::Select);
        }
        self.fit();
    }

    /// these lines of a project are run on what is open: they came after what its copy holds (home_copy.rs)
    pub(crate) fn read_later(&mut self, lines: &[String]) {
        self.project.replaying = true;
        self.read_lines(&lines.join("\n"));
        self.project.replaying = false;
    }

    fn read_lines(&mut self, text: &str) -> usize {
        let mut n = 0;
        if crate::start_log::on() {
            crate::start_log::mark(crate::start_log::Kind::Files, "project file read", &format!("{} bytes, {} lines", text.len(), text.lines().count()));
        }
        // the number of a command among the commands of the file (for the start log)
        let mut number = 0;
        self.project.held_begin();
        self.project.begins(text);
        for line in &crate::project::entries(text) {
            if line.starts_with(crate::project::REFUSED) {
                self.project.keep_mark(line);
            } else if line.starts_with('#') {
                // a note
            } else if crate::built_with::is_line(line) {
                // (the numbers of the script: never those of the program, and nothing waits for them)
                if let Err(why) = self.project.run(line) {
                    self.project.hold(line, &why);
                }
            } else if line.starts_with("param:set ") {
                // (`ahead` has it)
            } else if let Some(why) = self.project.waits(&self.project.inner_of(line)) {
                self.project.hold(line, &why);
            } else {
                #[cfg(test)]
                if self.project.refuse_at == Some(self.project.recipe().len()) {
                    self.project.hold(line, "a test");
                    continue;
                }
                let before = self.project.held_look();
                number += 1;
                // (someone waits for it at a window and may have had enough)
                if self.watch.as_ref().is_some_and(|w| !w.before(&self.project, number, line)) {
                    break;
                }
                self.replayed += 1;
                let timed = crate::start_log::command(number, line);
                let since = std::time::Instant::now();
                let ran = self.run_quiet(line);
                drop(timed);
                crate::times::command(number, line, since);
                if ran {
                    self.project.held_went(line, before);
                    n += 1;
                } else {
                    let why = self.note.clone();
                    self.project.hold(line, &why);
                }
            }
        }
        crate::start_log::replayed();
        n
    }

    // a typed name arrived: save the project, or the active part, under it
    fn asked(&mut self, what: &'static str, name: &str) {
        if what == "flange_preset" {
            self.flange_save_preset(name);
            return;
        }
        if what == "flange" {
            // "3 60 250 50": side 3, raised by 60 degrees, 250 high, a rim of 50; "3 off"
            let w: Vec<&str> = name.split_whitespace().collect();
            let cmd = match w.len() {
                2 if w[1] == "off" => format!("sheet.flange sides {} off", w[0]),
                3 => format!("sheet.flange sides {} angle {} height {}", w[0], w[1], w[2]),
                4 => format!("sheet.flange sides {} angle {} height {} rim {}", w[0], w[1], w[2], w[3]),
                _ => format!("sheet.flange {name}"),
            };
            self.run(&cmd);
            return;
        }
        let kind = crate::fullfile::PROJECTS[..3].iter().find(|e| crate::fullfile::ends(name, &[e])).copied();
        let full = what == "save_full";
        let what = if full { "save" } else { what };
        let (folder, ending) = if full { ("projects", ".cdg") } else if what == "save" { ("projects", kind.unwrap_or(self.default_ending())) } else { ("parts", ".cadaster-part") };
        let dir = crate::places::named(&self.folder(), folder);
        let _ = std::fs::create_dir_all(&dir);
        self.write_native(what, &dir.join(format!("{}{ending}", name.trim_end_matches(ending))));
    }

    /// writes the project ("save") or the active part in the format of the program
    pub(crate) fn write_native(&mut self, what: &str, path: &std::path::Path) {
        if what == "save" {
            self.save_project_to(path);
            return;
        }
        let text = format!("# CADaster part {}: the commands that make it\n{}\n", self.part_doc().name, self.project.part_lines(self.project.part).join("\n"));
        self.note = match crate::keeping::write(path, text) {
            Ok(()) => format!("saved {} (File > Insert part brings it back)", path.display()),
            Err(e) => format!("! not saved: {e}"),
        };
    }

    /// a project nothing was done in yet takes the up axis of the settings
    pub(crate) fn up_from_settings(&mut self) {
        if self.set.s("model.up_axis").trim().eq_ignore_ascii_case("y") && self.project.up != 'y' {
            let was = self.project.up;
            let _ = self.project.run("up axis y");
            self.corner_follows(was);
        }
    }

    /// leaves the open sketch and shows the bodies
    pub(crate) fn look_at_bodies(&mut self) {
        self.mode = Mode::Model;
        self.tool(Tool::Select);
    }

    // an empty project; the file of the old one is kept beside it with -old in its name
    fn new_project(&mut self) {
        if let Err(e) = self.keep_old() {
            self.note = format!("! no new project: {e}");
            return;
        }
        self.empty_project();
        self.up_from_settings();
        self.keep();
        self.note = String::from("new empty project; the one before is kept as project-old.cadaster");
    }

    /// everything of the open project is gone; no file is touched
    pub(crate) fn empty_project(&mut self) {
        let mut fresh = Project::new();
        (fresh.height, fresh.quality, fresh.detail, fresh.fillet_tolerance) = (self.project.height, self.project.quality, self.project.detail, self.project.fillet_tolerance);
        self.project = fresh;
        self.tell_densities();
        self.project_name = None;
        (self.section, self.section_by, self.section_side) = (false, None, None);
        crate::addons::sheet::unfold_play::clear(self);
        if crate::panels::now(self).is_some_and(|p| !p.stays) {
            self.panel.shut();
        }
        self.forget();
        self.mode = Mode::Sketch;
        self.tool(self.first_tool());
        self.corner();
    }

    /// the labels of the selected rows (what the commands on existing rows act on by default)
    pub(crate) fn selected_labels(&self) -> Vec<String> {
        let count = self.project.nodes.len();
        let rows: Vec<usize> = if self.picks.is_empty() { self.picked.into_iter().collect() } else { self.picks.clone() };
        rows.into_iter().filter(|i| *i < count).map(|i| self.project.nodes[i].name.clone()).collect()
    }

    pub(crate) fn run_quiet(&mut self, cmd: &str) -> bool {
        // (a command of a file that says something wrong: verbs_files.rs `old_text` left it as it is written)
        if crate::verbs_files::is_new(cmd) && !crate::verbs_files::is_param(cmd) {
            return self.run_commands(cmd, &mut |a, l| a.run_quiet(l), &mut |_, _| true);
        }
        let up = self.project.up;
        let ok = self.run_line(cmd);
        if self.project.up != up {
            self.corner_follows(up);
        }
        self.move_follows_log();
        ok
    }

    fn run_line(&mut self, cmd: &str) -> bool {
        // a file that was added to the project, with its own lines (project_added.rs): nothing is filled in
        if crate::project::is_added(cmd) {
            (self.project.imports.dir, self.project.imports.write) = (Some(self.folder()), self.swin.files);
            let done = self.project.run(cmd);
            let ok = done.is_ok();
            self.note = done.unwrap_or_else(|e| format!("! {e}"));
            return ok;
        }
        // `select row "A" "B"` / `select off`: chooses the rows like a click does; it is not a
        // step of the model: not logged, not undone
        if cmd.split_whitespace().next() == Some("select") {
            return match crate::pairs::select_rows(cmd).and_then(|names| names.iter().map(|n| self.project.find(n)).collect::<Result<Vec<usize>, String>>()) {
                Ok(rows) => {
                    self.note = match rows.len() {
                        0 => String::from("nothing is selected"),
                        1 => format!("selected {}", self.project.name_of(rows[0])),
                        n => format!("selected {n} rows: {}", rows.iter().map(|i| self.project.name_of(*i)).collect::<Vec<_>>().join(", ")),
                    };
                    (self.picked, self.picks) = (rows.last().copied(), rows);
                    self.project.selection = self.selected_labels();
                    true
                }
                Err(e) => {
                    self.note = format!("! {e}");
                    false
                }
            };
        }
        // `about`: a question (about.rs); `measure face|edge`: what a face or an edge is (face_info.rs)
        if cmd.trim() == "about" {
            self.note = self.about_words();
            // of the start of this window (the status line has one line: it follows on it)
            if let Some(s) = crate::start_log::summary() {
                self.note = format!("{}  |  {s}", self.note);
            }
            return true;
        }
        if matches!(cmd.split_whitespace().take(2).collect::<Vec<_>>()[..], ["measure", "face" | "edge"]) {
            return self.measure_info(cmd);
        }
        // `mesh.holes`: a question (recognising.rs)
        if cmd.split_whitespace().next() == Some("mesh.holes") {
            (self.project.imports.dir, self.project.imports.write) = (Some(self.folder()), self.swin.files);
            return self.mesh_holes(cmd);
        }
        // `measure ...`: a question (measure.rs), it needs the view and the settings; not logged, not undone
        if cmd.split_whitespace().next() == Some("measure") {
            return self.measure_command(cmd);
        }
        // `aux mode on|off`: what the next drawn things are; like `select` not a step of the model
        if cmd.split_whitespace().take(2).collect::<Vec<_>>() == ["aux", "mode"] {
            return match cmd.split_whitespace().nth(2) {
                Some(v @ ("on" | "off")) => {
                    self.aux_mode = v == "on";
                    self.note = String::from(if self.aux_mode { "auxiliary mode is on: the next lines, rectangles, polygons and circles are auxiliary (short dashes, never part of an outline)" } else { "auxiliary mode is off: drawn things are real again" });
                    true
                }
                _ => {
                    self.note = format!("! aux mode needs on or off (it is {} now)", if self.aux_mode { "on" } else { "off" });
                    false
                }
            };
        }
        self.project.selection = self.selected_labels();
        let had = self.project.nodes.iter().any(|n| matches!(&n.kind, Kind::Part(d) if d.part.is_some()));
        // which details of negative bodies are cut: a switch of the program, not a step of
        // the project (it is not written into the project file)
        let w: Vec<&str> = cmd.split_whitespace().collect();
        if matches!(w.first(), Some(&"flange" | &"sheet.flange")) {
            // a side without a flange starts with what the L tab last accepted, else the settings
            let pick = |last: &str, plain: &str| self.set.s(last).trim().parse::<f64>().ok().filter(|v| v.is_finite() && *v > 0.0).unwrap_or_else(|| self.set.n(plain));
            let d = [pick("sheet.flange_l_angle", "sheet.flange_angle_deg"), pick("sheet.flange_l_size", "sheet.flange_height_mm")];
            self.project.part_doc_mut().flange_default = d;
        }
        if w.first() == Some(&"detail") {
            let mut d = self.project.detail;
            let done = crate::pairs::detail_pairs(cmd).map(|(h, s, c)| {
                d.holes = h.unwrap_or(d.holes);
                d.sinks = s.unwrap_or(d.sinks);
                d.chamfer = c.unwrap_or(d.chamfer);
            });
            return match done {
                Ok(()) => {
                    self.project.detail = d;
                    self.project.settle();
                    self.note = format!("detail: holes {}, countersinks and counterbores {}, chamfer on hole edges {} mm", if d.holes { "on" } else { "off" }, if d.sinks { "on" } else { "off" }, d.chamfer);
                    if let Some(t) = self.project.trouble().first() {
                        self.note = format!("{}   ! {t}", self.note);
                    }
                    true
                }
                Err(e) => {
                    self.note = format!("! {e}");
                    false
                }
            };
        }
        // `parts`: the parts list, a question
        if w.first() == Some(&"parts") {
            self.tell_densities();
            let shown = match w.get(1).copied() {
                Some("shown") => true,
                Some("all") => false,
                None => self.set.s("parts.count") == "shown",
                Some(x) => {
                    self.note = format!("! parts: all (hidden ones too) or shown, not {x}");
                    return false;
                }
            };
            self.note = self.project.parts_text(shown);
            return true;
        }
        // `replace .. with <a part of a library>`: that command is filled in like one that stands alone
        let whole = cmd;
        let (front, cmd) = match crate::project::replaced_by(cmd) {
            Some((front, made)) => (Some(front), self.long_as_before(whole, made)),
            None => (None, cmd.to_string()),
        };
        let cmd = cmd.as_str();
        // values only the window knows are written into the command: the size and the length of
        // a standard part (settings), thickness, radius and k of a sheet (settings and sheet table)
        let (mut cmd_filled, mut window_defaults) = crate::addons::window_defaults(self, cmd);
        // in the auxiliary mode a drawn thing gets the word aux (the log keeps it, so a replay
        // does not depend on the mode)
        if self.aux_mode && matches!(w.first(), Some(&"rect" | &"line" | &"poly" | &"ngon" | &"circle" | &"chain" | &"spline" | &"ellipse" | &"parabola" | &"conic")) && !w.contains(&"aux") {
            cmd_filled += " aux";
        }
        let cmd = cmd_filled.as_str();
        // standard parts by size: the sizes of the library are written into the command
        let mut warning = None;
        let full = crate::addons::filled(self, cmd).map(|f| {
            f.map(|f| {
                window_defaults.extend(f.said);
                warning = f.warning;
                f.line
            })
        });
        let full = match full.or_else(|| crate::addons::written_out(&self.lib, cmd)) {
            Some(Ok(full)) => full,
            Some(Err(e)) => {
                self.note = format!("! {e}");
                return false;
            }
            None => cmd.to_string(),
        };
        let full = front.map_or(full.clone(), |f| format!("{f} {full}"));
        let opens = w.first() == Some(&"step.open");
        let count = self.project.nodes.len();
        if opens || matches!(w.first(), Some(&"stl.open" | &"mesh.recognise")) {
            // the copies of the files lie beside the program; a script without `files` writes none
            (self.project.imports.dir, self.project.imports.write) = (Some(self.folder()), self.swin.files);
        }
        self.project.number_names = self.set.s("names.number") != "on_clash";
        self.project.split_one = self.set.s("parts.on_one") != "all";
        self.tell_densities();
        self.project.hide_tools = self.set.s("model.keep_tool") == "off";
        self.project.loft_ruled = self.set.s("loft.between") == "ruled";
        self.project.loft_by_length = self.set.s("loft.match") == "length";
        self.project.sweep_zero = self.set.s("sweep.seat") == "zero";
        self.project.sweep_upright = self.set.s("sweep.keep") == "upright";
        self.project.mesh_fit = self.mesh_fit();
        self.project.recognising = self.recognising();
        self.project.offset_sharp = self.set.s("offset.corners") == "sharp";
        (self.project.text_stroke, self.project.text_gap) = self.text_sizes();
        self.project.point_level = self.set.s("sketch.direction_axes") == "horizontal";
        self.project.shell_out = self.set.s("shell.side") == "out";
        self.project.over_edge = self.set.s("sketch.over_edge") != "refuse";
        self.project.inner_holes = self.set.s("sketch.inner_outlines") != "ignore";
        self.project.take_apart = self.set.s("model.delete_repeated") == "apart";
        self.project.follow = self.set.s("negative.follow") != "off";
        crate::combining::follow_settings(&self.set);
        crate::built_with::follow_settings(&self.set);
        // (a new script begins with what the program has; one of a file with what stands in it)
        if self.project.recipe().is_empty() && !self.project.replaying && !self.project.of_file {
            self.project.with = crate::built_with::With::program();
        }
        let open_before = crate::wall_open::openings(&self.project);
        match self.project.run(&full) {
            Ok(m) => {
                self.note = match window_defaults.is_empty() {
                    true => m,
                    false => format!("{m} (by default: {})", window_defaults.join(", ")),
                };
                if let Some(t) = warning {
                    self.note = format!("{}   ! {t}", self.note);
                }
                self.note += &crate::wall_open::warning(&open_before, &self.project);
                // a hole of a fastener that could not be cut is said at once
                if let Some(t) = self.project.trouble().first() {
                    self.note = format!("{}   ! {t}", self.note);
                }
                // the first body of the first part is shown whole; later the view stays
                let alone = self.project.nodes.iter().filter(|n| matches!(&n.kind, Kind::Part(d) if !d.free)).count() == 1;
                if alone && !had && self.part_doc().part.is_some() {
                    self.fit();
                }
                if opens && count < self.project.nodes.len() {
                    self.step_shown(count);
                }
                if w.first() == Some(&"stl.open") && count < self.project.nodes.len() {
                    self.mesh_opened(count);
                }
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    /// the grid step in mm that is wide enough on the screen
    pub(crate) fn step(&self) -> f64 {
        let k = self.view.scale(self.size.0, self.size.1);
        *[1.0, 5.0, 10.0, 50.0, 100.0].iter().find(|s| *s * k >= self.set.n("sketch.grid_min_pixels")).unwrap_or(&500.0)
    }

    /// a point of the active sketch on the screen
    pub(crate) fn px(&self, p: [f64; 2]) -> [f64; 3] {
        self.view.at(&self.sketch_frame().at(p[0], p[1], 0.0), self.size.0, self.size.1)
    }

    pub(crate) fn on_sketch(&self, sx: f64, sy: f64) -> Option<[f64; 2]> {
        let f: Frame = self.sketch_frame();
        self.view.on_plane(sx, sy, self.size.0, self.size.1, &f)
    }

    /// the point of the sketch under the mouse: an existing point when near, else the grid;
    /// a line is kept level or plumb when it nearly is. None: the plane is seen from its edge
    pub(crate) fn snap(&self, sx: f64, sy: f64) -> Option<[f64; 2]> {
        self.catch(sx, sy).map(|c| c.0)
    }

    // a point near a helper line goes onto it; near two of them, onto their crossing
    pub(crate) fn on_helpers(&self, raw: [f64; 2], reach: f64) -> Option<[f64; 2]> {
        let k = self.view.scale(self.size.0, self.size.1);
        let off = |(p, d): &([f64; 2], [f64; 2])| (raw[0] - p[0]) * d[1] - (raw[1] - p[1]) * d[0];
        let all = self.helper_lines();
        let near: Vec<&([f64; 2], [f64; 2])> = all.iter().filter(|a| off(a).abs() * k <= reach).collect();
        let (p, d) = *near.first()?;
        if let Some((q, e)) = near.iter().skip(1).find(|(_, e)| (d[0] * e[1] - d[1] * e[0]).abs() > num!(angle.parallel.boolean)) {
            let t = ((q[0] - p[0]) * e[1] - (q[1] - p[1]) * e[0]) / (d[0] * e[1] - d[1] * e[0]);
            return Some([p[0] + d[0] * t, p[1] + d[1] * t]);
        }
        // (along a level or upright one the grid counts)
        let s = self.step();
        match (d[0] == 0.0, d[1] == 0.0) {
            (true, _) => return Some([p[0], (raw[1] / s).round() * s]),
            (_, true) => return Some([(raw[0] / s).round() * s, p[1]]),
            _ => {}
        }
        let t = (raw[0] - p[0]) * d[0] + (raw[1] - p[1]) * d[1];
        Some([p[0] + d[0] * t, p[1] + d[1] * t])
    }

    /// an empty project: the next drawing begins a sketch on XY, and the two helper lines it will get are shown and caught already
    fn origin_lines_wait(&self) -> bool {
        self.project.nodes.is_empty() && self.set.s("sketch.origin_lines") != "off"
    }

    /// a command `sketch ...` as the window writes it: always with the pair origin_lines (setting sketch.origin_lines), before the name
    pub(crate) fn sketch_line(&self, line: &str) -> String {
        let (plane, name) = line.find(" name ").map_or((line, ""), |k| line.split_at(k));
        format!("{plane} {} {}{name}", crate::pairs::ORIGIN_LINES, if self.set.s("sketch.origin_lines") == "off" { "off" } else { "on" })
    }

    /// a shape that was drawn with the mouse. With no sketch open it begins one on XY, which gets its helper lines like every one the window makes
    pub(crate) fn drawn_run(&mut self, cmd: &str) -> bool {
        let begins = !self.project.sketch_open() && self.set.s("sketch.origin_lines") != "off" && self.run(&self.sketch_line("sketch xy"));
        let ok = self.run(cmd);
        if begins && !ok {
            // (refused: no empty sketch stays behind)
            let said = std::mem::take(&mut self.note);
            self.run("undo");
            self.note = said;
        }
        ok
    }

    /// the endless helper lines that are seen and caught
    pub(crate) fn helper_lines(&self) -> Vec<([f64; 2], [f64; 2])> {
        if !self.shows(crate::mends::SHOW_AUX) {
            return vec![];
        }
        let mut v = self.sketch_doc().aux().to_vec();
        if self.origin_lines_wait() {
            v.extend(crate::doc::ORIGIN_LINES);
        }
        v
    }

    // the direction of the sketch line or helper line under the mouse
    fn pick_direction(&self, sx: f64, sy: f64) -> Option<[f64; 2]> {
        if let Sel::Line(i) = self.pick_sketch(sx, sy) {
            // an arc has no direction
            if !self.sketch_doc().is_straight(i) {
                return None;
            }
            let (a, b) = self.sketch_doc().line(i);
            let l = dist(a, b).max(num!(guard.division.window));
            return Some([(b[0] - a[0]) / l, (b[1] - a[1]) / l]);
        }
        let raw = self.on_sketch(sx, sy)?;
        let k = self.view.scale(self.size.0, self.size.1);
        let reach = self.set.n("sketch.pick_pixels");
        self.helper_lines().iter().find(|(p, d)| ((raw[0] - p[0]) * d[1] - (raw[1] - p[1]) * d[0]).abs() * k <= reach).map(|a| a.1)
    }

    /// the direction of the helper line the tool would make now
    pub(crate) fn helper_direction(&self, degrees: f64) -> Option<[f64; 2]> {
        let b = self.base?;
        let a: f64 = match self.tool {
            Tool::Square => 90.0,
            Tool::Angle => degrees,
            _ => 0.0,
        };
        let (s, c) = a.to_radians().sin_cos();
        Some([b[0] * c - b[1] * s, b[0] * s + b[1] * c])
    }

    // the line or circle of the sketch under the mouse
    /// the lines of every shown sketch, in space: its row, the two ends of a piece. A part has
    /// no sketch to draw: what it was made of is its history
    pub(crate) fn sketch_lines(&self) -> Vec<(usize, [f64; 3], [f64; 3])> {
        let mut out = vec![];
        if !self.shows(crate::mends::SHOW_SKETCHES) {
            return out;
        }
        for (i, node) in self.project.nodes.iter().enumerate() {
            let Kind::Part(d) = &node.kind else { continue };
            if !d.free || !self.project.visible(i) {
                continue;
            }
            let (t, s) = self.project.pose_of(i);
            let (f, lines, circles) = d.drawn_with(self.shows(crate::mends::SHOW_AUX));
            let put = |p: [f64; 2]| {
                let q = project::apply(&t, f.at(p[0], p[1], 0.0));
                [q[0] + s[0], q[1] + s[1], q[2] + s[2]]
            };
            out.extend(lines.iter().map(|(a, b)| (i, put(*a), put(*b))));
            for (c, r) in circles {
                let at = |j: usize| {
                    let a = j as f64 / 48.0 * std::f64::consts::TAU;
                    put([c[0] + r * a.cos(), c[1] + r * a.sin()])
                };
                out.extend((0..int!(samples.along.window_sketch_lines)).map(|j| (i, at(j), at(j + 1))));
            }
        }
        out
    }

    // the sketch whose line lies under the mouse
    pub(crate) fn sketch_under(&self, sx: f64, sy: f64) -> Option<usize> {
        let mut best = (self.set.n("sketch.pick_pixels"), None);
        for (i, a, b) in self.sketch_lines() {
            let (a, b) = (self.view.at(&a, self.size.0, self.size.1), self.view.at(&b, self.size.0, self.size.1));
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let t = (((sx - a[0]) * dx + (sy - a[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
            let d = (a[0] + dx * t - sx).hypot(a[1] + dy * t - sy);
            if d < best.0 && !self.covered(a[0] + dx * t, a[1] + dy * t, a[2] + (b[2] - a[2]) * t) {
                best = (d, Some(i));
            }
        }
        best.1
    }

    pub(crate) fn pick_sketch(&self, sx: f64, sy: f64) -> Sel {
        let mut best = (self.set.n("sketch.pick_pixels"), Sel::None);
        // only an open sketch that is shown has lines to take
        if !self.project.sketch_open() || !self.project.visible(self.project.open) {
            return best.1;
        }
        if !self.open_sketch_seen() {
            return best.1;
        }
        for i in self.sketch_doc().lines_there() {
            if self.hidden_aux(Sel::Line(i)) {
                continue;
            }
            for w in self.sketch_doc().line_points(i).windows(2) {
                let (a, b) = (self.px(w[0]), self.px(w[1]));
                let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                let t = (((sx - a[0]) * dx + (sy - a[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
                let d = (a[0] + t * dx - sx).hypot(a[1] + t * dy - sy);
                if d < best.0 && !self.covered(a[0] + dx * t, a[1] + dy * t, a[2] + (b[2] - a[2]) * t) {
                    best = (d, Sel::Line(i));
                }
            }
        }
        let Some(m) = self.on_sketch(sx, sy) else { return best.1 };
        for i in self.sketch_doc().circles_there() {
            if self.hidden_aux(Sel::Circle(i)) {
                continue;
            }
            let (c, r) = self.sketch_doc().circle(i);
            let d = (dist(m, c) - r).abs() * self.view.scale(self.size.0, self.size.1);
            // the point of the circle nearest to the mouse
            let k = r / dist(m, c).max(num!(guard.division.mesh_bend));
            let q = self.px([c[0] + (m[0] - c[0]) * k, c[1] + (m[1] - c[1]) * k]);
            if d < best.0 && !self.covered(q[0], q[1], q[2]) {
                best = (d, Sel::Circle(i));
            }
        }
        best.1
    }

    // the body under the mouse: its node and the triangle that was hit
    pub(crate) fn pick_body_pub(&self, sx: f64, sy: f64) -> Option<(usize, usize)> {
        self.pick_body(sx, sy)
    }

    fn pick_body(&self, sx: f64, sy: f64) -> Option<(usize, usize)> {
        // the face of a cut is no face of the body: the part is hit there, but none of its faces
        self.pick_front(sx, sy).filter(|b| self.cap_depth(sx, sy) != Some(b.0)).map(|b| (b.1, b.2))
    }

    // the same with its depth on the screen
    pub(crate) fn pick_front(&self, sx: f64, sy: f64) -> Option<(f64, usize, usize)> {
        let (w, h) = self.size;
        let mut best: Option<(f64, usize, usize)> = None;
        let cap = self.cap_depth(sx, sy);
        for (i, node) in self.project.nodes.iter().enumerate() {
            let _ = node;
            let Some(p) = self.part_of(i).filter(|_| self.project.visible(i)) else { continue };
            // a sheet part that is shown flat is picked where it is seen
            let flat = crate::addons::sheet::unfold_play::picked(self, i);
            // (nothing of a body lies outside its ball)
            if flat.is_none() && !self.ball_holds(p, sx, sy, 1.0) {
                continue;
            }
            let p = flat.as_ref().map_or(p, |f| &*f.0);
            let pts: Vec<[f64; 3]> = p.points.iter().map(|q| self.view.at(q, w, h)).collect();
            // the nearest triangle of this part, and whether it is seen from the inside
            let mut own: Option<(f64, usize, bool)> = None;
            for (n, t) in p.triangles.iter().enumerate() {
                let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if area.abs() < num!(area.zero.sheet_app) {
                    continue;
                }
                let u = ((b[0] - sx) * (c[1] - sy) - (b[1] - sy) * (c[0] - sx)) / area;
                let v = ((c[0] - sx) * (a[1] - sy) - (c[1] - sy) * (a[0] - sx)) / area;
                if u < 0.0 || v < 0.0 || u + v > 1.0 {
                    continue;
                }
                let z = u * a[2] + v * b[2] + (1.0 - u - v) * c[2];
                if own.is_none_or(|k| z > k.0) && !self.cut_away(sx, sy, z) {
                    own = Some((z, n, area > 0.0));
                }
            }
            // from the inside only through the cut face of the section: that lies in front
            let own = own.map(|(z, n, inside)| (if inside { cap.map_or(z, |c| c.max(z)) } else { z }, n));
            if let Some((z, n)) = own.filter(|o| best.is_none_or(|k| o.0 > k.0)) {
                best = Some((z, i, flat.as_ref().map_or(n, |f| f.1[n] as usize)));
            }
        }
        best
    }

    // the edge of a body near the mouse: the node of its part and the edge
    fn pick_edge(&self, sx: f64, sy: f64) -> Option<(usize, usize)> {
        let (w, h) = self.size;
        let mut best = (self.set.n("mouse.edge_pixels"), None);
        for (i, node) in self.project.nodes.iter().enumerate() {
            let _ = node;
            let Some(p) = self.part_of(i).filter(|_| self.project.visible(i)) else { continue };
            if crate::addons::sheet::unfold_play::picked(self, i).is_some() {
                // edges are measured on the folded body only
                continue;
            }
            if !self.ball_holds(p, sx, sy, best.0 + 1.0) {
                continue;
            }
            for (e, line) in p.edges.iter().enumerate().filter(|(e, _)| !p.edge_left_out(*e, self.seams_on())) {
                for s in line.windows(2) {
                    let (a, b) = (self.view.at(&p.points[s[0] as usize], w, h), self.view.at(&p.points[s[1] as usize], w, h));
                    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
                    let t = (((sx - a[0]) * dx + (sy - a[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
                    let d = (a[0] + t * dx - sx).hypot(a[1] + t * dy - sy);
                    if d < best.0 {
                        // a part of a STEP file has many edges: one that lies behind a face
                        // does not take the mouse from that face (nor while edges are ticked)
                        if (p.read.is_some() || self.rounding().is_some()) && self.pick_front(a[0] + t * dx, a[1] + t * dy).is_some_and(|f| f.0 > a[2] + t * (b[2] - a[2]) + 2.0) {
                            continue;
                        }
                        best = (d, Some((i, e)));
                    }
                }
            }
        }
        best.1
    }

    /// the body of a row at its place in space
    pub(crate) fn part_of(&self, node: usize) -> Option<&crate::model::Part> {
        self.project.placed.get(node)?.as_ref()
    }

    /// the plane of the open sketch in space; with no sketch open the plane XY, where drawing
    /// starts one (while a panel changes the active part: the plane of the step it changes)
    pub(crate) fn sketch_frame(&self) -> Frame {
        if !self.project.sketch_open() && (self.pull().is_none() || !self.project.has_part()) {
            return WORLD;
        }
        let (f, (t, s)) = (self.doc().frame(), self.project.pose_of(self.project.at()));
        let o = project::apply(&t, f.o);
        Frame { o: [o[0] + s[0], o[1] + s[1], o[2] + s[2]], u: project::apply(&t, f.u), v: project::apply(&t, f.v), n: project::apply(&t, f.n) }
    }

    /// a point of the part of this row, given in space, as the part itself sees it
    fn own_point(&self, node: usize, p: [f64; 3]) -> [f64; 3] {
        let (t, s) = self.project.pose_of(node);
        project::apply(&project::back(&t), [0, 1, 2].map(|k| p[k] - s[k]))
    }

    /// the thread tag on the round face of this triangle, when there is one; and in any
    /// case the circle that made the face: sketch (from 1), circle
    pub(crate) fn thread_at(&self, node: usize, tri: usize) -> Option<((usize, usize), Option<crate::doc::ThreadTag>)> {
        let p = self.part_of(node)?;
        let c = p.triangles.get(tri)?.map(|i| p.points[i as usize]);
        let spot = self.own_point(node, [0, 1, 2].map(|k| (c[0][k] + c[1][k] + c[2][k]) / 3.0));
        let Kind::Part(d) = &self.project.nodes[self.project.owner(node)].kind else { return None };
        let made = d.round_made_by(spot)?;
        Some((made, d.threads().into_iter().find(|t| (t.sketch, t.circle) == made)))
    }

    /// what a sketch can snap to on the bodies: where their edges go through the plane of
    /// the open sketch, as points of that sketch
    pub(crate) fn body_points(&self) -> Vec<[f64; 2]> {
        let f = self.sketch_frame();
        let mut out = vec![];
        for i in 0..self.project.nodes.len() {
            let Some(p) = self.part_of(i).filter(|_| self.project.visible(i)) else { continue };
            for q in p.crossings(f.o, f.n, self.seams_on()) {
                let d = [0, 1, 2].map(|k| q[k] - f.o[k]);
                out.push([d[0] * f.u[0] + d[1] * f.u[1] + d[2] * f.u[2], d[0] * f.v[0] + d[1] * f.v[1] + d[2] * f.v[2]]);
            }
        }
        out
    }

    // a plane through the axis of the round face that is selected, turned to the one who
    // looks; the picture is cut open there and a new sketch lies on it. The sketch has
    // the axis as its vertical line through the origin, so Revolve turns around that axis.
    fn section_on_axis(&mut self) {
        let Some((node, tri)) = self.face else { return };
        let axis = self.thread_at(node, tri).and_then(|((sketch, circle), _)| match &self.project.nodes[self.project.owner(node)].kind {
            Kind::Part(d) => d.axis_of(sketch, circle),
            _ => None,
        });
        let Some((o, a)) = axis else {
            self.note = String::from("! a plane through the axis needs a cylinder or hole made by a circle of a sketch");
            return;
        };
        // into space, then the normal: towards the eye, square to the axis
        let (t, s) = self.project.pose_of(node);
        let (o, a) = (project::apply(&t, o).map(|x| x), project::apply(&t, a));
        let o = [o[0] + s[0], o[1] + s[1], o[2] + s[2]];
        let eye = self.view.turn[2];
        let k = eye[0] * a[0] + eye[1] * a[1] + eye[2] * a[2];
        let mut n = [0, 1, 2].map(|i| eye[i] - a[i] * k);
        let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if l < num!(length.zero_edge.boolean) {
            self.note = String::from("! you look along the axis: turn the view a little first, the plane is turned towards you");
            return;
        }
        n = n.map(|x| x / l);
        let u = [a[1] * n[2] - a[2] * n[1], a[2] * n[0] - a[0] * n[2], a[0] * n[1] - a[1] * n[0]];
        let nums: Vec<String> = [o, u, a, n].iter().flatten().map(|v| format!("{v}")).collect();
        if self.run(&self.sketch_line(&format!("sketch {} name Axis sketch", crate::pairs::frame_text(&nums)))) {
            self.sketch_begun(Tool::Line);
            self.section_start(None);
            self.note = String::from("section through the axis: the cut bodies show their outline; the mouse snaps to its corners. The axis is the vertical line through the origin: Revolve turns around it");
        }
    }

    /// the rows that are moved together: the selected ones without those that lie in a
    /// selected assembly (the assembly takes them along)
    pub(crate) fn movers(&self) -> Vec<usize> {
        let inside = |mut i: usize| {
            while let Some(p) = self.project.nodes[i].parent {
                if self.picks.contains(&p) {
                    return true;
                }
                i = p;
            }
            false
        };
        self.picks.iter().copied().filter(|i| *i < self.project.nodes.len() && !inside(*i)).collect()
    }

    /// the middle of what is moved and the length of the move arrows in mm
    pub(crate) fn mover(&self) -> Option<([f64; 3], f64)> {
        if self.tool != Tool::Move || self.mode != Mode::Model {
            return None;
        }
        let mut mids = vec![];
        for i in self.movers() {
            for p in self.project.parts_in(i).into_iter().chain((0..self.project.nodes.len()).filter(|c| *c == i)) {
                mids.extend(self.part_of(p).map(|b| b.middle));
                // a sketch: the middle of its lines
                if let Kind::Part(d) = &self.project.nodes[p].kind {
                    if d.free {
                        let (m, f, (t, s)) = (d.sketch_middle(), d.frame(), self.project.pose_of(p));
                        let q = project::apply(&t, f.at(m[0], m[1], 0.0));
                        mids.push([0, 1, 2].map(|k| q[k] + s[k]));
                    }
                }
            }
        }
        if mids.is_empty() {
            return None;
        }
        let n = mids.len() as f64;
        let mid = [0, 1, 2].map(|k| mids.iter().map(|m| m[k]).sum::<f64>() / n);
        Some((mid, self.set.n("model.move_arrow_pixels") / self.view.scale(self.size.0, self.size.1)))
    }

    /// where a handle of the move tool sits: 0, 1, 2 the tips of the arrows along X, Y, Z;
    /// 3, 4, 5 the balls that turn around X, Y, Z (each sits beside the next axis)
    pub(crate) fn handle(mid: [f64; 3], len: f64, k: usize) -> [f64; 3] {
        let mut p = mid;
        match k < 3 {
            true => p[k] += len,
            false => {
                let axis = k - 3;
                p[(axis + 1) % 3] += len * 0.55;
                p[(axis + 2) % 3] += len * 0.55;
            }
        }
        p
    }

    // a click chose a row or nothing. Shift+click adds a row to the selected ones; once
    // several are selected a plain click adds too. A click on a selected row takes it out
    // (toggle; the right click for the menu does not). A click on nothing changes nothing:
    // Esc empties the selection.
    fn choose(&mut self, node: Option<usize>, toggle: bool) {
        let Some(n) = node else { return };
        match self.picks.iter().position(|p| *p == n) {
            Some(at) if toggle => {
                self.picks.remove(at);
            }
            Some(_) => {}
            None if self.shift || self.ctrl || self.picks.len() >= 2 => self.picks.push(n),
            None => self.picks = vec![n],
        }
        self.picked = self.picks.last().copied();
        self.pull_follows();
    }

    // a copy or an instance of a row; it is selected and the move arrows come up
    fn duplicate(&mut self, node: usize, word: &str, more: &str) {
        if self.run(format!("{word} row {} {more}", self.project.name_of(node)).trim_end()) {
            let new = self.project.nodes.len() - 1;
            self.forget();
            (self.picked, self.picks) = (Some(new), vec![new]);
            self.mode = Mode::Model;
            self.tool(Tool::Move);
            self.show_in_tree(new);
            self.note = format!("{}; drag an arrow, or click one and type the way in mm", self.note);
        }
    }

    pub(crate) fn in_panel(&self, sx: f64, sy: f64) -> bool {
        sy < self.ribbon_drawn_h() || sx < self.tree_w()
    }

    /// the mouse moved; true: the picture must be drawn again
    pub fn moved(&mut self, sx: f64, sy: f64) -> bool {
        self.screen_touched();
        if self.swin.open {
            // a list opened from the settings window is on top of it
            if self.popup.as_ref().is_some_and(|p| p.drag != 0) {
                let (dx, dy) = (sx - self.mouse.0, sy - self.mouse.1);
                self.mouse = (sx, sy);
                self.popup_moved(sx, sy, dx, dy);
                return true;
            }
            crate::settings_window::moved(self, sx, sy);
            return true;
        }
        let (dx, dy) = (sx - self.mouse.0, sy - self.mouse.1);
        self.mouse = (sx, sy);
        if self.tip_off.is_some() && self.tip_spot() != self.tip_off {
            self.tip_off = None;
        }
        if let Some(c) = self.click {
            self.far |= (sx - c.0).hypot(sy - c.1) > self.set.n("mouse.click_pixels");
        }
        if self.popup_moved(sx, sy, dx, dy) {
            return true;
        }
        if let Some(off) = self.tree_drag {
            self.tree_wide(sx - off);
            return true;
        }
        if let Some((_, from, dragged)) = &mut self.grab {
            *dragged |= (sy - *from).abs() > self.set.n("mouse.click_pixels");
            return true;
        }
        if crate::panels::drag(self, dx, dy) {
            return true;
        }
        if self.carry.is_some() {
            if let Some((d, _)) = self.carried().filter(|_| self.far) {
                self.note = format!("moving {} by {} {} mm; release to drop", self.pieces_words(), short(d[0]), short(d[1]));
            }
            return true;
        }
        if self.chosen.from.is_some() || self.hold_moved() {
            return true;
        }
        let lit = self.drag == Drag::None && self.hand_hover();
        if self.drag == Drag::None && crate::panels::moved(self, sx, sy) {
            return true;
        }
        match self.drag {
            Drag::Turn if self.far => {
                let k = self.set.n("mouse.rotate_degrees_per_pixel").to_radians();
                self.view.drag(dx * k, dy * k);
            }
            Drag::Pan if self.far => self.view.pan(dx, dy, self.size.0, self.size.1),
            // not farther than a click may move yet
            Drag::Turn | Drag::Pan => {}
            Drag::None => {
                // the border of the tree lights up under the mouse, nothing behind it does
                let edge = self.on_tree_edge(sx - dx, sy - dy);
                if self.on_tree_edge(sx, sy) {
                    (self.hover, self.hover_edge, self.hover_sel) = (None, None, Sel::None);
                    return true;
                }
                // a tool that takes regions: the region under the mouse
                if self.region_moved(sx, sy) {
                    return true;
                }
                // what lies under the mouse: an edge first, else a face
                let (was, was_edge) = (self.hover, self.hover_edge);
                let seen = !self.in_panel(sx, sy) && self.menu.is_none() && self.tools_menu.is_none();
                let free = self.mode == Mode::Model && seen;
                // in a sketch its own lines and circles come first, then the edges of bodies
                let was_sel = self.hover_sel;
                self.hover_sel = match self.mode == Mode::Sketch && self.tool == Tool::Select {
                    _ if !seen => Sel::None,
                    true => self.pick_piece(sx, sy),
                    false if self.mode == Mode::Sketch || self.tool == Tool::MeasureAngle => self.pick_sketch(sx, sy),
                    false => Sel::None,
                };
                self.hover_edge = if seen && self.hover_sel == Sel::None { self.pick_edge(sx, sy) } else { None };
                self.hover = if free { self.pick_body(sx, sy) } else { None };
                // a region of the open sketch, where nothing else of it lies under the mouse
                let region = self.region_under(sx, sy).filter(|_| seen);
                if region.is_some() {
                    self.hover = None;
                }
                if self.region_lit(region) || was_sel != self.hover_sel || self.hover_sel != Sel::None {
                    return true;
                }
                let changed = was.map(|h| (h.0, self.face_id(h))) != self.hover.map(|h| (h.0, self.face_id(h))) || was_edge != self.hover_edge;
                return lit || edge || changed || self.hover_edge.is_some() || self.menu.is_some() || self.tools_menu.is_some() || sy < self.ribbon_drawn_h() || (self.mode == Mode::Sketch && self.tool != Tool::Select);
            }
        }
        true
    }

    fn face_id(&self, f: (usize, usize)) -> Option<u32> {
        self.part_of(f.0).and_then(|p| p.face_of.get(f.1).copied())
    }

    pub fn mouse_at(&self) -> (f64, f64) {
        self.mouse
    }

    /// turns the view by degrees (the arrow keys)
    pub fn turn(&mut self, right: f64, down: f64) {
        self.view.drag(right.to_radians(), down.to_radians());
    }

    // a click in the 3d view: selects the body and the face under the mouse
    pub(crate) fn select_at(&mut self, sx: f64, sy: f64, toggle: bool) {
        self.face = self.pick_body(sx, sy);
        let cut = self.pick_front(sx, sy).map(|b| b.1).filter(|_| self.face.is_none());
        // (Ctrl or Shift on another face of a selected part, or a plain click on one: the part stays selected; a second click on the one
        // chosen face takes the part out, as ever)
        let fresh = self.face.and_then(|f| self.face_id(f).map(|id| (f.0, id)));
        let same = fresh.is_some_and(|f| self.chosen.faces == [f]);
        let more = toggle && (self.ctrl || self.shift);
        // (a click in empty space lets everything go; with Ctrl or Shift held the selection stays)
        if self.face.is_none() && cut.is_none() && !(self.ctrl || self.shift) {
            (self.picked, self.picks) = (None, vec![]);
            self.chosen.faces.clear();
            self.pull_follows();
        }
        let stays = fresh.is_some_and(|f| self.picks.contains(&f.0) && (more || !same));
        self.choose(self.face.map(|f| f.0).or(cut), toggle && !stays);
        let picks = &self.picks;
        self.chosen.faces.retain(|f| picks.contains(&f.0));
        // the face stays marked only on a part that is selected
        self.face = self.face.filter(|f| self.picks.contains(&f.0));
        if toggle || !fresh.is_some_and(|f| self.chosen.faces.contains(&f)) {
            self.face_click(more);
        }
        let count = self.chosen.faces.len();
        if more && count > 1 {
            if let Some(n) = self.picked {
                self.show_in_tree(n);
            }
            self.note = format!("selected: {count} faces (Delete takes them out)");
            return;
        }
        if let Some(n) = self.picked {
            self.show_in_tree(n);
        }
        self.note = match self.face {
            Some((node, tri)) => {
                let flat = self.face_frame(node, tri).is_some();
                let thread = match self.thread_at(node, tri) {
                    Some((_, Some(t))) => format!(": thread M{} x {}, {}, length {} mm (a tag: the body is smooth)", short(t.diameter), short(t.pitch), if t.inside { "inside" } else { "outside" }, short(t.length)),
                    _ => String::new(),
                };
                let read = self.part_of(node).and_then(|p| crate::stepin::face_words(p, *p.face_of.get(tri)? as usize)).zip(self.step_measures(node));
                if let Some((words, measures)) = read {
                    self.note = format!("selected: {words} of {}; {measures}", self.project.nodes[node].name);
                    return;
                }
                format!("selected: a {} face of {}{}{thread}", if flat { "flat" } else { "round" }, self.project.nodes[node].name, if flat { " (double click or right click: sketch on it)" } else { "" })
            }
            None => match cut {
                Some(n) if self.picks.contains(&n) => format!("selected: {} (its cut face: no face of the body)", self.project.nodes[n].name),
                _ if self.picks.is_empty() => String::from("nothing selected"),
                _ => format!("selected: {} (unchanged)", self.selected_words()),
            },
        };
    }

    /// a button went up (left, middle or right)
    pub fn release(&mut self, button: &str) {
        if self.swin.open {
            if self.popup_release() {
                return;
            }
            return crate::settings_window::release(self, button);
        }
        if let (Some(m), "middle") = (self.middle.take(), button) {
            // (moved farther than a click may, it was a drag, also when it came back)
            if (m.0 - self.mouse.0).hypot(m.1 - self.mouse.1) <= self.set.n("mouse.click_pixels") && !self.far {
                self.drag = Drag::None;
                self.click = None;
                if self.typing_name() || !crate::panels::middle(self) {
                    self.key('\n');
                }
                return;
            }
        }
        if self.popup_release() {
            return;
        }
        self.drag = Drag::None;
        if self.tree_drag.take().is_some() {
            return self.tree_keep();
        }
        if self.hold_release(button) {
            return;
        }
        let click = self.click.take().filter(|_| !self.far);
        if self.frame_taken() {
            return;
        }
        let grab = self.grab.take();
        if crate::panels::drop(self, button) {
            return;
        }
        if button == "right" {
            // a right click (not a drag) opens the menu of what is under the mouse
            let Some((sx, sy)) = click else { return };
            if !self.in_panel(sx, sy) && crate::panels::right(self) {
                return;
            }
            let at = (sx.min(self.size.0 as f64 - self.set.n("layout.menu_width")), sy);
            (self.menu_rest, self.tools_menu) = (vec![], None);
            if sx < self.tree_w() && sy >= self.bar_h() {
                if let Some(on) = self.tree_menu(sy) {
                    self.menu = Some((on, at.0, at.1));
                    return;
                }
                match self.tree_row(sy) {
                    Some(None) => self.menu = Some((On::Root, at.0, at.1)),
                    Some(Some(node)) => {
                        // the tools of what is selected (a sketch keeps its own menu)
                        if !self.project.is_sketch(node) && (!self.picks.is_empty() || self.picked.is_some()) && self.tools_open((sx, sy), (sx, sy), Some(On::Node(node)), None) {
                            return;
                        }
                        let fresh = self.picks.is_empty() && !self.project.is_sketch(node);
                        if let Some(l) = self.tree_at(sy) {
                            self.tree_choose(&l, button);
                        }
                        (self.face, self.chosen.faces) = (None, vec![]);
                        if !(fresh && self.tools_open((sx, sy), (sx, sy), Some(On::Node(node)), None)) {
                            self.menu = Some((On::Node(node), at.0, at.1));
                        }
                    }
                    None => {}
                }
            } else if (self.mode == Mode::Model || self.tool == Tool::Select) && !self.in_panel(sx, sy) {
                // a piece of the open sketch: it is picked (when it is not already), and its own menu opens
                if self.piece_right(sx, sy) {
                    self.menu = Some((On::Pieces, at.0, at.1));
                    return;
                }
                // a line of a sketch under the mouse: the menu of its row
                if let Some(node) = self.sketch_under(sx, sy) {
                    self.choose(Some(node), false);
                    (self.face, self.chosen.faces) = (None, vec![]);
                    self.menu = Some((On::Node(node), at.0, at.1));
                    return;
                }
                self.mode = Mode::Model;
                let edge = self.pick_edge(sx, sy);
                // on a body, with something selected already: that stays, the tools are for it
                let there = self.pick_body(sx, sy).is_some() || self.pick_front(sx, sy).is_some() || edge.is_some();
                if there && (!self.picks.is_empty() || self.picked.is_some()) && self.tools_open((sx, sy), (sx, sy), None, edge) {
                    return;
                }
                self.select_at(sx, sy, false);
                if self.tools_open((sx, sy), (sx, sy), None, edge) {
                    return;
                }
                if let Some((node, tri)) = self.face {
                    self.menu = Some((On::Face(node, tri), at.0, at.1));
                } else if let Some((_, node, _)) = self.pick_front(sx, sy) {
                    // the face of a cut: the menu of the part
                    self.menu = Some((On::Node(node), at.0, at.1));
                }
            }
            return;
        }
        if button != "left" {
            return;
        }
        if let Some((node, _, dragged)) = grab {
            if dragged {
                match self.tree_row(self.mouse.1).filter(|_| self.mouse.0 < self.tree_w()) {
                    // (a folder of instances is a view: nothing is moved into it)
                    Some(Some(_)) if self.tree_at(self.mouse.1).is_some_and(|l| matches!(l.what, crate::tree_view::What::Folder(_) | crate::tree_view::What::Body)) => {
                        self.note = String::from("! this folder only shows equal parts together: nothing is moved into it");
                        false
                    }
                    Some(None) => self.run(&format!("move row {} to root", self.project.name_of(node))),
                    Some(Some(to)) if to != node => self.run(&format!("move row {} to {}", self.project.name_of(node), self.project.name_of(to))),
                    _ => false,
                };
            }
            return;
        }
        if self.carry.is_some() {
            return self.piece_drop();
        }
        let Some((sx, sy)) = click.filter(|_| self.mode == Mode::Model) else { return };
        if self.tool == Tool::MeasureAngle {
            return self.angle_click(sx, sy);
        }
        if self.tool == Tool::Measure || (self.ctrl && self.shift) {
            match self.measure_from {
                Some(_) => self.measure_end(sx, sy),
                None => {
                    self.measure_start();
                }
            }
            return;
        }
        if self.move_takes_piece(sx, sy) {
            return;
        }
        if self.move_takes_sketch(sx, sy) {
            return;
        }
        if self.region_click(sx, sy) {
            return;
        }
        self.select_at(sx, sy, true);
    }

    /// a double click with the left button: on a flat face it starts a sketch there, on a
    /// part in the tree it makes that part the active one
    pub fn double(&mut self, sx: f64, sy: f64) {
        if crate::building::busy(self) {
            return;
        }
        if self.swin.open {
            if self.popup.is_some() && self.popup_press(sx, sy, "left") {
                return;
            }
            return crate::settings_window::press(self, sx, sy, "left");
        }
        if self.on_tree_edge(sx, sy) {
            let first = Settings::all().find(|s| s.0 == "layout.tree_width").and_then(|s| s.1.parse().ok());
            self.tree_wide(first.unwrap_or(250.0));
            return self.tree_keep();
        }
        if sx < self.tree_w() && sy >= self.bar_h() {
            if let Some(Some(node)) = self.tree_row(sy) {
                // a sketch: it is opened; a part: it is the active one; anything else: as its first
                // menu line
                match self.tree_at(sy) {
                    // a folder: folded or unfolded
                    Some(l) if matches!(l.what, crate::tree_view::What::Folder(_)) => return self.fold(&l),
                    Some(l) if l.what != crate::tree_view::What::Row => return,
                    _ => {}
                }
                match self.project.nodes[node].kind {
                    Kind::Part(_) if self.project.is_sketch(node) => self.open_sketch(node),
                    Kind::Part(_) | Kind::Sharer(_) => self.menu_do(On::Node(node), "Activate (make it the active part)"),
                    _ => {
                        if let Some(first) = self.menu_items(On::Node(node)).first().cloned() {
                            self.menu_do(On::Node(node), &first);
                        }
                    }
                }
            }
            return;
        }
        // (a fast second click on a panel is a click of its own too)
        if self.piece_double(sx, sy) {
            return;
        }
        if self.move_holds(sx, sy) || self.hold_waits() || crate::panels::over(self, sx, sy) {
            return self.press(sx, sy, "left");
        }
        if self.mode == Mode::Model && !self.in_panel(sx, sy) {
            self.face = self.pick_body(sx, sy);
            if self.face.is_some() {
                self.step_on_face(Op::Add);
            }
        }
    }

    pub(crate) fn face_frame(&self, node: usize, tri: usize) -> Option<Frame> {
        self.part_of(node).and_then(|p| p.face_plane(tri))
    }

    pub fn typing_name(&self) -> bool {
        self.cline.open || self.form_types() || self.naming.is_some() || self.asking.is_some() || self.swin.typing() || self.pui.editor.is_some()
    }

    /// letters for a name (ascii only: the built-in font has no other letters yet)
    pub fn text(&mut self, s: &str) {
        if crate::building::busy(self) {
            return;
        }
        self.tip_off = self.tip_spot();
        if self.editor_text(s) {
            return;
        }
        if self.swin.open {
            return crate::settings_window::text(self, s);
        }
        if self.cline_text(s) || (self.asking.is_none() && self.naming.is_none() && self.form_text(s)) {
            return;
        }
        let most = self.set.n("layout.name_max_letters") as usize;
        if let Some((what, typed)) = &mut self.asking {
            typed.extend(s.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_' | '.')).take(60usize.saturating_sub(typed.len())));
            self.note = match *what {
                "flange" => format!("flange: {typed}_   (side angle height mm [rim mm], Enter bends, Esc cancels)"),
                _ => format!("name: {typed}_   (Enter saves, Esc cancels)"),
            };
            return;
        }
        if let Some((_, name)) = &mut self.naming {
            name.extend(s.chars().filter(|c| (' '..='~').contains(c)).take(most.saturating_sub(name.len())));
        }
    }

    /// the wheel over the tree slides it: up and down, with Shift left and right
    fn tree_wheel(&mut self, steps: f64) {
        let rows = self.rows();
        let step = self.row_h() * self.set.n("layout.tree_wheel_rows");
        if self.shift {
            let longest = rows.iter().map(|r| crate::letters::wide(&self.project.nodes[r.row].name) + 320.0 + r.depth as f64 * 16.0).fold(0.0, f64::max);
            self.tree_scroll.0 = (self.tree_scroll.0 - steps * step).clamp(0.0, (longest - self.tree_w() / 2.0).max(0.0));
        } else {
            let all = (rows.len() + 2) as f64 * self.row_h();
            self.tree_scroll.1 = (self.tree_scroll.1 - steps * step).clamp(0.0, (all - (self.size.1 as f64 - self.bar_h())).max(0.0));
        }
    }

    // slides the tree so that the row of this node is seen
    pub(crate) fn show_in_tree(&mut self, node: usize) {
        let Some(n) = self.line_of(node) else { return };
        let (y, room) = ((n + 1) as f64 * self.row_h(), self.size.1 as f64 - self.bar_h() - 2.0 * self.row_h());
        if y < self.tree_scroll.1 {
            self.tree_scroll.1 = y;
        } else if y > self.tree_scroll.1 + room {
            self.tree_scroll.1 = y - room;
        }
    }

    pub(crate) fn tree_at(&self, sy: f64) -> Option<crate::tree_view::Line> {
        let row = ((sy - self.bar_h() - 8.0 + self.tree_scroll.1) / self.row_h()).floor();
        if row < 1.0 {
            return None;
        }
        self.rows().get(row as usize - 1).copied()
    }

    /// None: not on a row; Some(None): the row "Project"; Some(Some(node)); the folder
    /// "Sketches" gives the row it lies in
    pub(crate) fn tree_row(&self, sy: f64) -> Option<Option<usize>> {
        let row = ((sy - self.bar_h() - 8.0 + self.tree_scroll.1) / self.row_h()).floor();
        if row < 0.0 {
            return None;
        }
        if row == 0.0 {
            return Some(None);
        }
        self.tree_at(sy).map(|r| Some(r.row))
    }

    pub(crate) fn menu_items(&self, on: On) -> Vec<String> {
        let own = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<String>>();
        // how a part was made comes first: "Change step 2 (extrude 60 add)"
        let steps = |node: usize| match &self.project.nodes[if matches!(self.project.nodes[node].kind, Kind::Sharer(_)) { self.project.owner(node) } else { node }].kind {
            Kind::Part(d) if crate::addons::library::protected(d) => vec![],
            Kind::Part(d) if d.vase.is_some() => std::iter::once(String::from(crate::addons::vase::CHANGE)).chain(d.sketches().0.iter().enumerate().skip(1).map(|(i, s)| format!("Change step {} ({s})", i + 1))).collect(),
            Kind::Part(d) if d.gear.is_some() => std::iter::once(String::from(crate::addons::gears::CHANGE)).chain(d.sketches().0.iter().enumerate().skip(1).map(|(i, s)| format!("Change step {} ({s})", i + 1))).collect(),
            Kind::Part(d) if !d.free && !d.empty() => d.sketches().0.iter().enumerate().skip((d.read.is_some() || d.missing.is_some()) as usize).map(|(i, s)| format!("Change step {} ({s})", i + 1)).collect(),
            _ => vec![],
        };
        let node = match on {
            On::Rows(l) => return self.line_menu(&l),
            On::Pieces => return self.piece_menu(),
            On::Root => return own(&["New sketch on XY", "New sketch on XZ", "New sketch on YZ", "New part", "New assembly", "Save STEP of the whole project (one file)", crate::menus::STL_ALL]),
            On::Face(node, tri) => {
                let mut v = steps(node);
                let locked = matches!(&self.project.nodes[self.project.owner(node)].kind, Kind::Part(d) if crate::addons::library::protected(d));
                if self.face_frame(node, tri).is_some() {
                    v.extend(own(&["Add material here (sketch)", "Cut material here (sketch)", "Cone cut on this face", "New part on this face (sketch)"]));
                    v.retain(|s| crate::model::CONES || !s.starts_with("Cone cut"));
                }
                match self.thread_at(node, tri) {
                    Some((_, t)) => v.push(crate::addons::fasteners::ribbon::menu_line(t.is_some())),
                    None => {}
                }
                if self.thread_at(node, tri).is_some() {
                    v.push(String::from("Section and sketch through the axis"));
                }
                if self.part_of(node).is_some_and(|p| p.flat.is_some()) {
                    v.push(String::from("Flat pattern (a new part beside it)"));
                }
                if self.flange_able(node) {
                    v.push(String::from("Flange on a side"));
                }
                if self.face_frame(node, tri).is_some() && !locked {
                    v.push(String::from(crate::hole_panel::HERE));
                }
                v.extend(own(&["Move", "Copy (a part of its own)", crate::through_panel::OWN, "Instance (the same part once more)", "Activate this part", "Hide this part"]));
                v.retain(|l| l != crate::through_panel::OWN || self.may_own(node));
                v.extend(self.more_lines(node));
                v.push(String::from(crate::deleting::MENU));
                v.extend(own(&["Save STEP of this part", "Delete this part"]));
                v.retain(|l| crate::addons::menu_on(self, l) && !(locked && crate::protect::changes(l)));
                return v;
            }
            On::Node(node) => node,
        };
        let n = &self.project.nodes[node];
        let eye = if n.shown { "Hide" } else { "Show" };
        match n.kind {
            Kind::Part(_) if self.project.is_sketch(node) => {
                let mut v = own(&["Open (draw in it)", "Move", "Copy (a sketch of its own)", "Rename", eye, "Delete"]);
                if n.parent.is_some() {
                    v.insert(2, String::from("Move out (to the project)"));
                }
                // the section by this sketch: a switch, and its other half
                let at = v.iter().position(|m| m == "Move").unwrap_or(1);
                v.splice(at..at, own(&[if self.section_node() == Some(node) { "Section off" } else { "Section here" }, "Flip section"]));
                v
            }
            Kind::Part(_) | Kind::Sharer(_) => {
                let mut v = steps(node);
                if self.part_of(node).is_some_and(|p| p.flat.is_some()) {
                    v.push(String::from("Flat pattern (a new part beside it)"));
                }
                if self.flange_able(node) {
                    v.push(String::from("Flange on a side"));
                }
                v.extend(own(&["Activate (make it the active part)", "Move", "Copy (a part of its own)", "Instance (the same part once more)", "Rename", eye, "Save STEP", if self.project.sketches_in(node).is_empty() { "Delete" } else { "Delete (with the sketches in it)" }]));
                if !self.project.sketches_in(node).is_empty() {
                    let at = v.iter().position(|l| l == "Copy (a part of its own)").map_or(v.len(), |k| k + 1);
                    v.insert(at, String::from("Copy (with its sketches)"));
                }
                self.put_more(node, &mut v);
                v.retain(|l| crate::addons::menu_on(self, l));
                v
            }
            Kind::Mesh(_) => own(&[crate::project::recognising::MENU, crate::mesh_panel::SECTION, "Move", "Rename", eye, "Delete"]),
            Kind::Array(_) => {
                let mut v = own(&[crate::array_panel::CHANGE, crate::array_panel::AGAIN, crate::array_panel::APART, "Move", "Copy (with a first one of its own)", "Rename", eye, "Save STEP", "Delete (the first one stays)"]);
                self.put_more(node, &mut v);
                v
            }
            Kind::Instance(_) if self.project.member_of(node).is_some() => own(&["Activate its part", crate::array_panel::SKIP, crate::array_panel::CHANGE, "Rename", eye]),
            Kind::Instance(_) => {
                let mut v = own(&["Activate (make it the active part)", "Move", crate::through_panel::OWN, "Instance (the same part once more)", "Rename", eye, "Delete"]);
                v.retain(|l| l != crate::through_panel::OWN || self.may_own(node));
                self.put_more(node, &mut v);
                v
            }
            Kind::Assembly => {
                let mut v = own(&["New part here", "New assembly here", "Move", "Copy (instances)", "Copy (own parts)", "Rename", eye, "Save STEP", "Delete (with all in it)"]);
                self.put_more(node, &mut v);
                v
            }
        }
    }

    // opens a sketch: it is drawn in from now on
    fn open_sketch(&mut self, node: usize) {
        crate::panels::leave_bodies(self);
        if self.run(&format!("activate row {}", self.project.name_of(node))) {
            let said = std::mem::take(&mut self.note);
            self.sketch_begun(Tool::Select);
            self.note = format!("{said}: draw, or click a line or circle to drag it; Extrude makes a part of it");
        }
    }

    // a step of the history of a part (number from 1): its panel opens with the numbers it has
    fn change_step(&mut self, node: usize, number: usize) {
        crate::panels::leave_bodies(self);
        let node = self.project.owner(node);
        if let Kind::Part(d) = &self.project.nodes[node].kind {
            if d.chamfer_of(number).is_some() {
                if self.run(&format!("activate row {}", self.project.name_of(node))) {
                    self.picked = Some(node);
                    self.chamfer_open(Some(number));
                }
                return;
            }
            if d.fillet_of(number).is_some() {
                if self.run(&format!("activate row {}", self.project.name_of(node))) {
                    self.picked = Some(node);
                    self.fillet_open(Some(number));
                }
                return;
            }
        }
        if !self.run(&format!("activate row {}", self.project.name_of(node))) || !self.run(&format!("edit sketch {number}")) {
            return;
        }
        self.forget();
        self.picked = Some(node);
        self.look_at_bodies();
        if self.doc().on_file() {
            self.note = format!("{}: {}; double click a flat face to sketch on it", self.doc().name, self.doc().missing.clone().unwrap_or_else(|| self.doc().sketches().0[0].clone()));
            return;
        }
        self.pull_open(self.doc().how());
    }

    pub(crate) fn menu_do(&mut self, on: On, what: &str) {
        if let On::Rows(l) = on {
            self.record(&format!("  menu: {what}"));
            return self.line_menu_do(&l, what);
        }
        if on == On::Pieces {
            self.record(&format!("  menu: {what}"));
            return self.piece_menu_do(what);
        }
        let node = match on {
            On::Root | On::Rows(_) | On::Pieces => None,
            On::Node(n) | On::Face(n, _) => Some(n),
        };
        let pick = node.map_or(String::from("activate root"), |n| format!("activate row {}", self.project.name_of(n)));
        self.record(&format!("  menu: {what}"));
        if let (Some(rest), Some(n)) = (what.strip_prefix("Change step "), node) {
            if let Some(number) = rest.split_whitespace().next().and_then(|s| s.parse().ok()) {
                self.change_step(n, number);
            }
            return;
        }
        if self.more_do(node, what) {
            return;
        }
        match (what, node) {
            (crate::hole_panel::HERE, _) => self.hole_open(),
            (crate::array_panel::AGAIN, Some(n)) => self.array_open_again(n),
            ("Activate (make it the active part)" | "Activate this part" | "Activate its part", Some(_)) => {
                self.run(&pick);
                self.sel = Sel::None;
                self.pending.clear();
            }
            ("New sketch on XY" | "New sketch on XZ" | "New sketch on YZ", _) => self.new_sketch(&what.replace("New sketch on", "On plane")),
            ("Open (draw in it)", Some(n)) => self.open_sketch(n),
            ("Move out (to the project)", Some(n)) => {
                self.run(&format!("move row {} to root", self.project.name_of(n)));
            }
            ("New part" | "New assembly" | "New part here" | "New assembly here", _) => {
                self.run(&pick);
                self.key(if what.contains("assembly") { 'a' } else { 'p' });
            }
            ("Add material here (sketch)", _) => self.step_on_face(Op::Add),
            ("Cut material here (sketch)", _) => self.step_on_face(Op::Cut),
            ("Cone cut on this face", _) => self.chamfer_on_face(),
            ("New part on this face (sketch)", _) => self.sketch_on_face(),
            (crate::deleting::MENU, _) => {
                self.delete_chosen();
            }
            ("Delete" | "Delete (with all in it)" | "Delete (with the sketches in it)" | "Delete this part", Some(n)) => self.delete(n),
            ("Save STEP of the whole project (one file)", _) => {
                if !self.wants_file(What::SaveStep(None)) {
                    self.save_all(None);
                }
            }
            ("Move", Some(n)) => {
                if !self.picks.contains(&n) {
                    self.picks = vec![n];
                }
                self.key('i');
            }
            ("Flange on a side", Some(_)) => {
                if self.run(&pick) {
                    self.flange_start();
                }
            }
            ("Section and sketch through the axis", _) => self.section_on_axis(),
            ("Section here" | "Section off" | "Flip section", Some(n)) => {
                let word = if what == "Flip section" { "flip" } else { "switch" };
                self.run(&format!("section row {} {word}", self.project.name_of(n)));
            }
            (crate::addons::fasteners::TAG, _) => self.thread_tag(true),
            (crate::addons::fasteners::UNTAG, _) => self.thread_tag(false),
            ("Flat pattern (a new part beside it)", Some(n)) => self.duplicate(n, "sheet.flat", ""),
            (crate::addons::vase::CHANGE, Some(n)) => crate::addons::vase::panel::open(self, Some(n)),
            (crate::addons::gears::CHANGE, Some(n)) => crate::addons::gears::panel::open(self, Some(n)),
            (crate::array_panel::CHANGE, Some(n)) => self.array_open(Some(n)),
            (crate::array_panel::APART, Some(n)) => {
                self.run(&format!("array row {} apart", self.project.name_of(n)));
            }
            (crate::array_panel::SKIP, Some(n)) => self.array_skip_one(n),
            ("Copy (a part of its own)" | "Copy (a sketch of its own)" | "Copy (with a first one of its own)", Some(n)) => self.duplicate(n, "copy", ""),
            ("Copy (with its sketches)", Some(n)) => self.duplicate(n, "copy", "sketches"),
            ("Copy (instances)", Some(n)) => self.duplicate(n, "copy", "parts instances"),
            ("Copy (own parts)", Some(n)) => self.duplicate(n, "copy", "parts copies"),
            ("Instance (the same part once more)", Some(n)) => self.duplicate(n, "instance", ""),
            (crate::through_panel::OWN, Some(n)) => self.own_do(n),
            (crate::project::recognising::MENU, Some(n)) => self.mesh_recognise(&[n]),
            (crate::mesh_panel::SECTION, Some(n)) => self.mesh_section(n),
            ("Rename", Some(n)) => self.naming = Some((n, String::new())),
            ("Hide" | "Hide this part", Some(n)) => {
                self.run(&format!("hide row {}", self.project.name_of(n)));
            }
            ("Show", Some(n)) => {
                self.run(&format!("show row {}", self.project.name_of(n)));
            }
            ("Save STEP" | "Save STEP of this part", Some(n)) => self.save(n),
            _ => {}
        }
    }

    // a bolt in the place of another one is as long, when the line does not say how long
    fn long_as_before(&self, whole: &str, made: String) -> String {
        let long = |cmd: &str| crate::addons::form_words(cmd.split_whitespace().next().unwrap_or("")).is_some_and(|f| f.names.iter().any(|n| n.0 == "length"));
        if !long(&made) || crate::pairs::has_word(&made, "length") {
            return made;
        }
        let named = crate::pairs::word_value(whole, "row").and_then(|r| self.project.find(r.trim_matches('"')).ok()).or(self.picked).filter(|i| *i < self.project.nodes.len());
        let length = named.and_then(|i| {
            let model = self.project.doc_at(i)?.model.clone()?;
            let mut w = model.split(' ');
            crate::addons::library::number_of(w.next()?, "length", &w.collect::<Vec<_>>()).map(str::to_string)
        });
        length.map_or(made.clone(), |l| format!("{made} length {l}"))
    }

    // forgets everything that points at rows of the tree (their numbers have changed)
    pub(crate) fn forget(&mut self) {
        self.hold_end();
        (self.chosen, self.hand) = (Default::default(), Default::default());
        self.picks.clear();
        (self.mv.axis, self.mv.drag) = (None, false);
        (self.sel, self.picked, self.face, self.hover, self.hover_edge, self.menu, self.naming) = (Sel::None, None, None, None, None, None, None);
        self.tools_menu = None;
        (self.measure_from, self.measured) = (None, None);
        self.angle_clear(true);
        self.pending.clear();
    }

    fn delete(&mut self, node: usize) {
        crate::panels::leave_bodies(self);
        if self.run(&format!("delete row {}", self.project.name_of(node))) {
            self.forget();
        }
    }

    /// where the pull arrow starts and where it points (in space): along the normal of the
    /// sketch; a height below 0 lies on the other side. Only a straight pull and the length
    /// of a sheet profile have an arrow.
    pub(crate) fn pull_arrow(&self) -> Option<([f64; 3], [f64; 3])> {
        self.pull().filter(|p| p.how == How::Pull || (p.how == How::Sheet && self.doc().has_profile()))?;
        let (f, m) = (self.sketch_frame(), self.doc().sketch_middle());
        Some((f.at(m[0], m[1], 0.0), f.n))
    }

    pub(crate) const PULL_PANEL: (f64, f64) = (crate::gui_numbers::default::panel::width, 212.0);

    /// the buttons of the panel that is open (extrude, revolve, cone cut or sheet): x, y,
    /// width, height, what it is
    pub(crate) fn pull_boxes(&self) -> Vec<(f64, f64, f64, f64, &'static str)> {
        self.pull_boxes_now()
    }

    // a thickness with the bending numbers the library has for it
    /// the sheet the Sheet button takes (thickness of the settings, the library row of it)
    pub(crate) fn sheet_of_pub(&self) -> Sheet {
        self.sheet_of(self.set.n("sheet.default_thickness_mm"), false)
    }

    pub(crate) fn sheet_of(&self, t: f64, flip: bool) -> Sheet {
        let row = self.lib.row_of(&self.sheet_material, t);
        Sheet { t: row.t, r: row.r, k: row.k.unwrap_or(library::k_of(row.r, row.t)), flip }
    }

    // opens the panel of one tool: straight extrude, revolve, cone cut or sheet
    pub(crate) fn pull_open(&mut self, how: How) {
        self.line_kept();
        // (a sketch that is picked but not open is opened: it is what shall be pulled)
        if let (false, Some(n)) = (self.project.sketch_open(), self.picked.filter(|n| self.project.is_sketch(*n))) {
            self.run(&format!("activate row {}", self.project.name_of(n)));
        }
        if !self.project.sketch_open() && (!self.project.has_part() || self.part_doc().empty()) {
            self.note = String::from("! no sketch is open: draw one first (Sketch tab), or double click one in the tree");
            return;
        }
        // the pull would change a part that is protected: no panel opens for it
        if let Some(e) = self.project.pull_locked() {
            self.note = format!("! {e}");
            return;
        }
        // a straight pull of a sketch gives parts of their own, one for every outline; with several
        // sketches selected (Shift) all of them are pulled. A sketch on a face of a part changes
        // that part. (with no sketch open the active part itself: the numbers of its last step)
        // (Revolve begins with a part of its own, whatever the sketch was used for before)
        self.pui.change = false;
        self.project.selection = self.selected_labels();
        self.proposal_begins();
        self.pull_free = how == How::Pull && self.project.sketch_open() && self.project.tied(self.project.open).is_none();
        self.pull_rows = match self.pull_free {
            true => self.picks.iter().filter(|i| self.project.is_sketch(**i)).map(|i| self.project.name_of(*i)).collect(),
            false => vec![],
        };
        if self.pull_rows.len() < 2 {
            self.pull_rows.clear();
        }
        self.project.doc_mut().end_region_choice();
        self.run_drop();
        self.pui.take_top = 0;
        self.pui.take_inner = None;
        if how == How::Sheet && self.sheet_material.is_empty() {
            self.sheet_material = self.part_words().material.unwrap_or(self.lib.material.clone());
        }
        let d = self.doc();
        // the sketch was made by this same tool before: start from what it has
        let same = d.how() == how && d.made();
        let angle = match how {
            How::Chamfer if !same => self.set.n("model.chamfer_angle_deg"),
            How::Pull | How::Chamfer if same => d.angle(),
            _ => 0.0,
        };
        // a sheet starts with what the sketch had, else with the thickness of the settings
        let sheet = (how == How::Sheet).then(|| d.sheet().map_or_else(|| self.sheet_of(self.set.n("sheet.default_thickness_mm"), false), |s| s.0));
        // a straight pull starts at 0: nothing is pulled until the arrow is dragged or a
        // height is typed. A sketch that was pulled before starts where it was (a cut
        // counts below 0).
        let h = match how {
            How::Sheet => d.sheet().map_or(self.set.n("sheet.default_length_mm"), |s| s.1),
            How::Pull if same && d.pulls_anywhere() => d.height(),
            How::Pull if same && d.op() == Op::Cut => -d.height(),
            How::Pull if same => d.height(),
            How::Pull => 0.0,
            _ => 1.0,
        };
        let screw = if same && matches!(how, How::Pull | How::Turn) { d.screw() } else { [0.0; 2] };
        let want = Pull { h, op: d.op(), how, angle, screw, sheet, drag: false };
        // what was picked before the tool (regions, lines that close an outline) is what it takes
        let picked = self.region_picks();
        crate::panels::open(self, &app_panels::PANEL, want);
        self.pui.pull_field = None;
        self.lean_start(same && how == How::Pull);
        if !self.pull_try(want) {
            // several outlines and a tool that takes one: the panel stays, and one is chosen there or with a click
            if !(how == How::Turn && self.region_tool() && self.doc().region_ids().len() > 1) {
                self.panel.shut();
                return;
            }
            self.pick_in_view();
            self.note = String::from("! revolve turns ONE outline: click it in the sketch, or tick it in the list of the panel");
            return;
        }
        self.mode = Mode::Model;
        self.tool(Tool::Select);
        self.region_begin(picked);
        if how == How::Pull && h == 0.0 {
            return;
        }
        self.note = String::from(match how {
            How::Pull => "drag the arrow, type a height, or use the panel; Enter accepts, Esc cancels",
            How::Turn => "the outline is turned around the vertical line through the sketch origin; Enter accepts, Esc cancels",
            How::Chamfer => "everything outside the cone through the circle is cut away; type the angle; Enter accepts, Esc cancels",
            How::Sheet => "sheet: thickness, side, length in the panel; Enter accepts, Esc cancels",
        });
    }

    /// the panel makes the first body of a part (or parts of their own); false: it changes a part by
    /// a step on one of its faces
    pub(crate) fn pull_first(&self) -> bool {
        match self.project.sketch_open() {
            true => self.project.tied(self.project.open).is_none() && !self.pui.change,
            false => self.doc().first(),
        }
    }

    // the open panel has other numbers now
    fn pull_new(&mut self, p: Pull) {
        if let Some(q) = self.pull_mut() {
            *q = p;
        }
    }

    // tries a way to make the sketch; false: the body cannot be built so (the note says why).
    // The height of a straight pull has a side: the first body of a part grows to either
    // side of its sketch; on a face, above 0 adds material and below 0 cuts into the part.
    pub(crate) fn pull_try(&mut self, want: Pull) -> bool {
        let good = self.pull_tried(want, false);
        // the cut that was proposed would take all of the part (the sketch it was made of is pulled once more): then it adds
        match !good && self.pui.proposal.proposed && self.note.contains("nothing would be left") {
            true => self.pull_tried(want, true),
            false => good,
        }
    }

    fn pull_tried(&mut self, mut want: Pull, none: bool) -> bool {
        // a pull of the open sketch: does it add or take away, and which rows (pulling.rs)
        let decided = want.how == How::Pull && self.project.sketch_open();
        if decided {
            want = self.pull_decided(want, none);
        }
        let first = self.pull_first();
        self.lean_hand(want.screw[0] == 0.0);
        match want.how {
            How::Pull if first => want.op = Op::New,
            How::Pull if decided || self.pui.proposal.anywhere => {}
            How::Pull if want.h > 0.0 => want.op = Op::Add,
            How::Pull if want.h < 0.0 => want.op = Op::Cut,
            How::Pull if want.op == Op::New => want.op = Op::Add,
            How::Pull => {}
            How::Chamfer => want.op = Op::Cut,
            // a free sketch makes a part, or changes the active one; one on a face changes the part it lies on
            How::Turn if !first && want.op == Op::New => want.op = Op::Add,
            How::Turn if first && self.pull_onto().is_none() => want.op = Op::New,
            How::Turn => {}
            How::Sheet => (want.h, want.op) = (want.h.max(num!(length.smallest_size.boolean)), Op::New),
        }
        let drag = self.pull().is_some_and(|p| p.drag);
        if want.how == How::Pull && want.h == 0.0 {
            // nothing is pulled yet: the sketch alone is shown
            self.project.cancel_preview();
            self.project.settle();
            self.pull_new(Pull { drag, ..want });
            self.note = String::from(match first {
                true => "height 0: drag the arrow (it points along the normal: plus), or type a height (minus: against the normal); Enter accepts",
                false => "height 0: drag the arrow (out of the body: plus, into it: minus), or type the height with its sign; where there is material it takes away, else it adds; Enter accepts",
            });
            return true;
        }
        if self.pull_free && want.how == How::Pull {
            // direct modeling: the outlines will become parts of their own; the arrow and
            // the number show the height, the parts appear when it is accepted
            // the body is shown while pulling (as one preview inside the sketch; accepting
            // takes it away again and makes the parts)
            let n = self.doc().choice_count().unwrap_or_else(|| self.doc().islands().len());
            self.project.cancel_preview();
            let mut tried = Ok(());
            if want.h != 0.0 {
                tried = self.project.preview(Make { h: want.h, op: want.op, how: want.how, angle: want.angle, screw: want.screw, sheet: want.sheet, anywhere: self.pui.proposal.anywhere });
            }
            self.project.settle();
            // sides with a lean of their own make one part of one outline: what the preview refuses the command would refuse too
            if let (Err(e), false) = (tried, self.lean_text().is_empty()) {
                self.note = format!("! {e}");
                return false;
            }
            self.pull_new(Pull { drag, ..want });
            self.note = match n {
                0 => String::from("! the sketch has no closed outline to pull"),
                _ => format!("{} mm: Enter makes {n} new part{} of the outline{} of this sketch{}; the sketch stays", short(want.h), if n == 1 { "" } else { "s" }, if n == 1 { "" } else { "s" }, if self.pull_rows.is_empty() { String::new() } else { format!(" and of the other {} selected sketches", self.pull_rows.len() - 1) }) + &self.pull_reason(want),
            };
            return n > 0;
        }
        let h = if want.how == How::Pull && !first && !self.pui.proposal.anywhere { want.h.abs() } else { want.h };
        // through the rows that are chosen (through_panel.rs), else on the part the sketch lies on
        let tried = match self.preview_by_rows(want) {
            Some(t) => t,
            None => self.project.preview(Make { h, op: want.op, how: want.how, angle: want.angle, screw: want.screw, sheet: want.sheet, anywhere: self.pui.proposal.anywhere }),
        };
        self.project.settle();
        match tried {
            Ok(()) => {
                self.pull_new(Pull { drag, ..want });
                self.note = match self.project.preview_doc().part.as_ref() {
                    Some(p) => match &p.flat {
                        Some(f) => format!("body: volume {:.3} mm3, {} faces; flat {} x {} mm, {} bends", p.volume, p.faces, short(f.width), short(f.length), f.bends.len()),
                        None => format!("body: volume {:.3} mm3, {} faces", p.volume, p.faces),
                    },
                    None => String::new(),
                } + &self.pull_says() + &self.pull_reason(want);
                true
            }
            Err(e) => {
                self.note = format!("! {e}");
                false
            }
        }
    }

    pub(crate) fn pull_set(&mut self, h: f64, op: Op) -> bool {
        let Some(p) = self.pull() else { return false };
        // (another height than the one that reaches all the way)
        self.pui.proposal.through = None;
        self.pull_try(Pull { h, op, ..p })
    }

    pub(crate) fn pull_end(&mut self, accept: bool) {
        let Some(p) = self.pull() else { return };
        if accept && p.how == How::Pull && p.h == 0.0 {
            self.note = String::from("! the height is 0: drag the arrow or type a height first (Esc closes the panel)");
            return;
        }
        // the regions chosen with the mouse, when they differ from the old rule
        let rg = if self.region_tool() { self.doc().region_words() } else { String::new() };
        // sides with a lean of their own: words only `extrude` has, it makes one part of one outline
        let lean = self.lean_text();
        self.panel.shut();
        self.run_drop();
        let before = self.project.nodes.len();
        match accept {
            true => {
                self.project.doc_mut().end_region_choice();
                // parts of their own are made beside the sketch: the body shown in it goes
                if self.pull_free {
                    self.project.cancel_preview();
                }
                let mut line = self.pull_line(p, &rg, &lean);
                // (a cut names the rows it reaches when that is not all of them; `anywhere` names them always)
                if p.how == How::Pull && !self.pull_free && self.project.sketch_open() && (self.pui.proposal.anywhere || self.pui.proposal.rows.is_some()) && self.pui.change | self.project.tied(self.project.open).is_some() {
                    let rows = self.pui.proposal.rows.clone().unwrap_or_else(|| self.project.pull_wants());
                    line += &format!(" row {}", rows.iter().map(|&r| self.project.name_of(r)).collect::<Vec<_>>().join(" "));
                }
                self.run(&line);
                (self.pui.proposal.anywhere, self.pui.proposal.rows) = (false, None);
                // the parts that were made are selected, the last of them is the chosen one
                if p.how == How::Pull && self.pull_free && !self.note.starts_with('!') && self.project.nodes.len() > before {
                    self.picks = (before..self.project.nodes.len()).collect();
                    self.picked = self.picks.last().copied();
                    (self.face, self.chosen.faces) = (None, vec![]);
                }
                // a sheet is of the material that was chosen in its panel
                if p.how == How::Sheet && !self.note.starts_with('!') && self.lib.material(&self.sheet_material).is_some() && self.part_words().material.as_deref() != Some(self.sheet_material.as_str()) {
                    let said = self.note.clone();
                    self.run(&format!("material name {} row {}", self.sheet_material, self.project.name_of(self.project.part)));
                    self.note = format!("{said}; {}", self.sheet_material);
                }
                self.close_pulled();
            }
            false => {
                self.project.cancel_preview();
                self.project.doc_mut().end_region_choice();
                self.project.settle();
                self.note = String::from("cancelled");
            }
        }
    }

    /// a row of the table of thicknesses was chosen: ONE row gives the whole set of the sheet
    /// (thickness, inside radius, K), as the lists of the library had them
    pub(crate) fn sheet_pick_row(&mut self, row: &[(String, String)]) {
        let num = |c: &str| row.iter().find(|r| r.0 == c).and_then(|r| r.1.trim().parse::<f64>().ok()).filter(|v| v.is_finite() && *v > 0.0);
        let (Some(p), Some(t), Some(r), Some(k)) = (self.pull(), num("t"), num("r"), num("K")) else { return };
        let flip = p.sheet.is_some_and(|s| s.flip);
        self.pull_try(Pull { sheet: Some(Sheet { t, r, k, flip }), ..p });
    }

    // a click on the open panel or on the tip of its arrow; true: it was used
    fn pull_press(&mut self, sx: f64, sy: f64) -> bool {
        let Some(p) = self.pull() else { return false };
        let (step, turn) = (self.set.n("model.height_step_mm"), self.set.n("model.angle_step_deg"));
        if let Some(b) = self.pull_boxes().into_iter().find(|b| sx >= b.0 && sx < b.0 + b.2 && sy >= b.1 && sy < b.1 + b.3) {
            match b.4 {
                "material" => {
                    let items: Vec<String> = self.lib.materials.iter().filter(|m| !m.thicknesses.is_empty() || m.name == self.lib.material).map(|m| m.name.clone()).collect();
                    self.popup_open("material", items);
                    true
                }
                "thickness" => {
                    self.open_table_list("thickness");
                    true
                }
                "tminus" | "tplus" | "side" => {
                    let old = p.sheet.unwrap_or(self.sheet_of(self.set.n("sheet.default_thickness_mm"), false));
                    let new = match b.4 {
                        "side" => Sheet { flip: !old.flip, ..old },
                        way => self.sheet_of(self.lib.step(old.t, if way == "tplus" { 1 } else { -1 }), old.flip),
                    };
                    self.pull_try(Pull { sheet: Some(new), ..p })
                }
                // plus is along the normal, minus against it, from every height
                "minus" => self.pull_set(if p.how == How::Pull { p.h - step } else { (p.h - step).max(0.0) }, p.op),
                "plus" => self.pull_set(p.h + step, p.op),
                "aminus" => self.pull_try(Pull { angle: p.angle - turn, screw: [0.0; 2], ..p }),
                "aplus" => self.pull_try(Pull { angle: p.angle + turn, screw: [0.0; 2], ..p }),
                // twist of a straight pull; pitch and turns of a helix
                "wminus" => self.pull_try(Pull { screw: [p.screw[0] - turn, 0.0], angle: 0.0, ..p }),
                "wplus" => self.pull_try(Pull { screw: [p.screw[0] + turn, 0.0], angle: 0.0, ..p }),
                "pminus" | "pplus" | "nminus" | "nplus" => {
                    let [mut pitch, mut turns] = p.screw;
                    // the first press on either starts with a pitch the outline fits into, and one turn
                    if turns == 0.0 && matches!(b.4, "pminus" | "pplus" | "nplus") {
                        let screw = [self.helix_pitch(), if b.4 == "nplus" { 0.25 } else { 1.0 }];
                        self.pull_try(Pull { screw, op: Op::New, ..p });
                        return true;
                    }
                    match b.4 {
                        "pminus" => pitch -= 0.5,
                        "pplus" => pitch += 0.5,
                        "nminus" => turns = (turns - 0.25).max(0.0),
                        _ => turns += 0.25,
                    }
                    if turns == 0.0 {
                        pitch = 0.0;
                    }
                    self.pull_try(Pull { screw: [pitch, turns], ..p })
                }
                "add" if p.how == How::Turn => self.turn_as(Op::Add),
                "cut" if p.how == How::Turn => self.turn_as(Op::Cut),
                "new" if p.how == How::Turn => self.turn_as(Op::New),
                // (with no sketch open the numbers of a step are changed: pulling.rs asks nothing there)
                "through" | "new" | "add" | "cut" if !self.project.sketch_open() && self.pull_first() => true,
                "through" if self.project.sketch_open() => self.pull_all_through(p),
                "through" => self.pull_through(),
                "new" => self.pull_parts(p),
                "add" if self.project.sketch_open() => self.pull_acts(p, Op::Add),
                "cut" if self.project.sketch_open() => self.pull_acts(p, Op::Cut),
                "add" => self.pull_set(p.h.abs(), Op::Add),
                "cut" => self.pull_set(-p.h.abs(), Op::Cut),
                _ => true,
            };
            return true;
        }
        if crate::panels::over(self, sx, sy) {
            return true;
        }
        // the whole arrow can be grabbed, the ball of a height below 0, and the rod from the sketch to it
        let (Some(arrow), Some((base, _))) = (self.pull_handle(), self.pull_arrow()) else { return false };
        let foot = self.view.at(&base, self.size.0, self.size.1);
        let stand = self.pull_reached().unwrap_or(foot);
        let (dx, dy) = (stand[0] - foot[0], stand[1] - foot[1]);
        let t = (((sx - foot[0]) * dx + (sy - foot[1]) * dy) / (dx * dx + dy * dy).max(num!(guard.division.mesh_bend))).clamp(0.0, 1.0);
        let on_rod = (foot[0] + dx * t - sx).hypot(foot[1] + dy * t - sy) <= gn!(pick.arrow);
        if arrow.hit(&self.view, self.size, (sx, sy)).is_some() || on_rod || (stand[0] - sx).hypot(stand[1] - sy) <= gn!(pick.knob) {
            if let Some(p) = self.pull_mut() {
                p.drag = true;
            }
            self.pui.arrow_at = Some((sx, sy));
            (self.hover, self.hover_edge) = (None, None);
            return true;
        }
        false
    }

    // the mouse drags the arrow: its move along the arrow on the screen changes the height
    fn pull_drag(&mut self, dx: f64, dy: f64) {
        let (Some(p), Some((base, dir)), Some(arrow)) = (self.pull(), self.pull_arrow(), self.pull_handle()) else { return };
        // the height kept exact while dragging, shown rounded
        let raw = p.h + crate::handle::Handle::new(base, dir, 0).along(&self.view, self.size, dx, dy);
        let round = if self.hold { 0.0 } else { self.set.n("model.drag_round_mm") };
        self.pull_raw = Some(self.pull_raw.unwrap_or(p.h) + (raw - p.h));
        let want = self.pull_raw.unwrap_or(raw);
        let want = if round > 0.0 { (want / round).round() * round } else { want };
        // (a way the arrow does not allow holds it at the sketch)
        self.pull_set(if arrow.ways[0] { want } else { want.max(0.0) }, p.op);
    }

    // the cone cut of the selected flat face: a cut sketch with a circle around the
    // middle of the face, then the panel with the cone angle
    fn chamfer_on_face(&mut self) {
        let Some((node, tri)) = self.face else { return };
        let Some((f, (mid, r))) = self.face_frame(node, tri).zip(self.part_of(node).and_then(|p| p.face_round(tri))) else {
            self.note = String::from("! click a flat face of a body first");
            return;
        };
        let dia = ((r * 2.0 * self.set.n("model.chamfer_circle_part") / 0.5).round() * 0.5).max(num!(march.step.window_chamfer_on_face));
        let _ = f;
        self.step_on_face(Op::Cut);
        // the middle of the face in the sketch that was just made on it
        let g = self.sketch_frame();
        let d = [0, 1, 2].map(|i| mid[i] - g.o[i]);
        let at = |a: [f64; 3]| d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
        if self.mode == Mode::Sketch && self.run(&format!("circle at {} {} radius {}", at(g.u), at(g.v), dia / 2.0)) {
            self.pull_open(How::Chamfer);
            if self.pull().is_none() {
                self.note = format!("{}; select the circle and type another diameter, then Cone cut", self.note);
            }
        }
    }

    // a sketch on the selected flat face that adds material to its part or cuts into it
    fn step_on_face(&mut self, op: Op) {
        let Some((node, f)) = self.face.and_then(|(node, tri)| self.face_frame(node, tri).map(|f| (node, f))) else {
            self.note = String::from("! click a flat face of a body first");
            return;
        };
        // the plane as the part itself sees it (the part or its instance may be moved and turned)
        let tri = self.face.map_or(0, |f| f.1);
        let spot = self.part_of(node).map(|p| {
            let c = p.triangles[tri].map(|i| p.points[i as usize]);
            [0, 1, 2].map(|k| (c[0][k] + c[1][k] + c[2][k]) / 3.0)
        });
        // (an instance is worked on where it stands: it becomes the active row itself)
        let row = if self.project.may_be_active(node) { node } else { self.project.owner(node) };
        let ((t, s), node) = (self.project.pose_of(node), self.project.owner(node));
        let inv = project::back(&t);
        let own = |p: [f64; 3]| project::apply(&inv, [0, 1, 2].map(|k| p[k] - s[k]));
        // when the face was made by a sketch of the part, the new sketch is tied to it by
        // name ("on 2 top") and follows it; else it gets the plane as twelve numbers
        let made = match (&self.project.nodes[node].kind, spot) {
            (Kind::Part(d), Some(p)) => d.face_made_by(own(p), project::apply(&inv, f.n)),
            _ => None,
        };
        let place = match made {
            Some((k, word)) => format!("on {k} face {word}"),
            None => crate::pairs::frame_text(&[own(f.o), project::apply(&inv, f.u), project::apply(&inv, f.v), project::apply(&inv, f.n)].iter().flatten().map(|v| format!("{v}")).collect::<Vec<String>>()),
        };
        if self.run(&format!("activate row {}", self.project.name_of(row))) && self.run(&self.sketch_line(&format!("sketch {} {place}", op.word()))) {
            self.sketch_begun(Tool::Rect);
        }
    }

    /// the buttons whose drag turns and moves the view (setting view.mouse)
    pub(crate) fn view_buttons(&self) -> (&'static str, &'static str) {
        if self.set.s("view.mouse") == "right_turns" { ("right", "middle") } else { ("middle", "right") }
    }

    /// a button went down (left, middle or right)
    pub fn press(&mut self, sx: f64, sy: f64, button: &str) {
        if crate::building::blocks(self, sx, sy, button) {
            return;
        }
        self.mouse = (sx, sy);
        self.notice.clear();
        self.tip_off = self.tip_spot();
        if button == "left" && self.hold_waits() {
            self.hold_end();
        }
        // a click ends a playing animation; the left one does nothing else
        if crate::addons::sheet::unfold_play::finish(self) && button == "left" {
            return;
        }
        if self.swin.open {
            if button == "middle" && self.popup_middle() {
                return;
            }
            if self.popup.is_some() && self.popup_press(sx, sy, button) {
                return;
            }
            return crate::settings_window::press(self, sx, sy, button);
        }
        // the row editor and the question of a table list, the help box
        if self.overlay_press(sx, sy, button) || self.code_press(sx, sy, button) {
            return;
        }
        if button == "left" && self.draw_mode_press(sx, sy) {
            return;
        }
        if button == "left" && self.cline_press(sx, sy) {
            return;
        }
        // the middle button pressed and let go on one spot confirms what is open (like
        // Enter); held and moved it navigates (view.mouse)
        if button == "middle" && self.popup_middle() {
            return;
        }
        self.middle = (button == "middle" && self.menu.is_none()).then_some((sx, sy));
        self.far = false;
        let (naming, asking) = (self.naming.take(), self.asking.take());
        if button == "middle" && (naming.is_some() || asking.is_some()) {
            (self.naming, self.asking) = (naming, asking);
            return;
        }
        self.click = Some((sx, sy));
        let panel = self.in_panel(sx, sy);
        if self.popup_press(sx, sy, button) {
            return;
        }
        if self.tools_press(sx, sy, button) {
            self.click = None;
            return;
        }
        if let Some((on, mx, my)) = self.menu.take() {
            let n = ((sy - my) / self.row_h()).floor();
            if button == "left" && sx >= mx && sx < mx + self.set.n("layout.menu_width") * 0.62 && n >= 0.0 {
                if let Some(what) = self.menu_shown(on).get(n as usize).cloned() {
                    self.menu_do(on, &what);
                }
            }
            self.click = None;
            return;
        }
        if button == "left" && self.on_tree_edge(sx, sy) {
            self.tree_drag = Some(sx - self.tree_w());
            self.click = None;
            return;
        }
        // the open tool panel: its buttons, and what it picks in the view
        if button == "left" && crate::panels::press(self, sx, sy) {
            self.click = None;
            return;
        }
        if button == "left" && self.region_press(sx, sy) {
            self.click = None;
            return;
        }
        let (turns, moves) = self.view_buttons();
        if !panel && button == moves {
            self.drag = Drag::Pan;
            return;
        }
        if !panel && button == turns {
            self.drag = Drag::Turn;
            return;
        }
        if button != "left" {
            return;
        }
        // the tab strip, the buttons, the corners of the groups
        if self.ribbon_press(sx, sy) {
            // (the release of this click is none in the view behind the ribbon: it hid the answer of the button)
            self.click = None;
            return;
        }
        if sx < self.tree_w() {
            // the eye at the left shows or hides a row with one click; a sketch row has
            // a section switch at its right
            if self.tree_press(sx, sy, button) {
                return;
            }
            if let (Some((node, sketch)), "left") = (self.tree_at(sy).map(|l| (l.row, l.what == crate::tree_view::What::Sketches)), button) {
                let name = self.project.name_of(node);
                if sx < 26.0 {
                    self.run(&match sketch {
                        true => format!("eye sketches {} row {name}", if self.project.nodes[node].folder { "off" } else { "on" }),
                        false => format!("{} row {name}", if self.project.nodes[node].shown { "hide" } else { "show" }),
                    });
                    self.click = None;
                    return;
                }
                if !sketch && self.project.is_sketch(node) && sx >= self.tree_w() - 26.0 {
                    // section by this sketch, on or off (it need not be the open one)
                    self.run(&format!("section row {name} switch"));
                    self.click = None;
                    return;
                }
            }
            // (Ctrl and Shift: tree_view.rs)
            if let Some(l) = self.tree_at(sy) {
                self.tree_choose(&l, button);
                self.grab = Some((l.row, sy, false));
            }
            return;
        }
        if let Some(k) = self.move_handle_at(sx, sy) {
            self.move_grab(k);
            self.click = None;
            return;
        }
        // sketch and bodies are worked on side by side: with the Select tool a click on a
        // line or circle of the open sketch takes that, a click anywhere else goes to the
        // bodies (their faces are chosen when the button is let go)
        if button == "left" && self.tool == Tool::Select && self.pull().is_none() && self.pick_sketch(sx, sy) == Sel::None {
            // a line of another sketch: that sketch becomes the open one
            if let Some(node) = self.sketch_under(sx, sy) {
                if self.run(&format!("activate row {}", self.project.name_of(node))) {
                    self.picked = Some(node);
                    self.note = format!("{} is open: click its lines to change them, draw with the tools of the Sketch tab; parts made of it stay as they are", self.project.nodes[node].name);
                }
            }
        }
        let on_sketch = button == "left" && self.tool == Tool::Select && self.pull().is_none() && self.pick_sketch(sx, sy) != Sel::None;
        if self.mode == Mode::Model && on_sketch {
            self.mode = Mode::Sketch;
        } else if self.mode == Mode::Sketch && self.tool == Tool::Select && !on_sketch {
            self.mode = Mode::Model;
            // (with Ctrl or Shift held a frame or a click adds to what is picked)
            if !(self.ctrl || self.shift) {
                (self.sel, self.sel_more) = (Sel::None, vec![]);
            }
        }
        // on something selected a drag moves it, beside it a drag draws a frame. The left button never turns the view
        if self.hold_press(sx, sy) || self.frame_press(sx, sy) || self.mode == Mode::Model {
            return;
        }
        if self.tool == Tool::Select {
            return self.piece_press(sx, sy);
        }
        let helper = matches!(self.tool, Tool::Parallel | Tool::Square | Tool::Angle);
        if helper && self.base.is_none() {
            self.base = self.pick_direction(sx, sy);
            self.note = String::from(if self.base.is_some() { "now click the point the helper line goes through" } else { "! click a line of the sketch or a helper line first" });
            return;
        }
        let Some(p) = self.snap(sx, sy) else {
            self.note = String::from("! the sketch plane is seen from its edge: turn the view first");
            return;
        };
        // (no -0 in a command)
        let p = p.map(|v| v + 0.0);
        if helper {
            if self.tool == Tool::Angle {
                self.pending = vec![p];
                self.note = String::from("type the angle in degrees and press Enter");
            } else if let Some(d) = self.helper_direction(0.0) {
                self.run(&format!("aux at {} {} dir {} {}", p[0], p[1], d[0], d[1]));
            }
            return;
        }
        if self.tool == Tool::Mark {
            return self.mark_at(p);
        }
        if self.tool == Tool::Spline {
            return self.spline_click(p);
        }
        if self.draw_click(p) {
            return;
        }
        if self.pending.last() == Some(&p) {
            return;
        }
        self.pending.push(p);
        let q = &self.pending;
        let round = self.set.n("sketch.circle_step_mm");
        let cmd = match (self.tool, q.len()) {
            (Tool::Hex, 2) => {
                let n = self.set.n("sketch.polygon_sides").max(3.0);
                let flats = 2.0 * dist(q[0], q[1]) * (std::f64::consts::PI / n).cos();
                format!("ngon at {} {} sides {n} across {flats} turn {}", q[0][0], q[0][1], (q[1][1] - q[0][1]).atan2(q[1][0] - q[0][0]).to_degrees())
            }
            (Tool::Rect, 2) => format!("rect from {} {} to {} {}", q[0][0], q[0][1], q[1][0], q[1][1]),
            (Tool::Circle, 2) => format!("circle at {} {} radius {}", q[0][0], q[0][1], (dist(q[0], q[1]) / round).round() * round),
            _ => return,
        };
        self.pending.clear();
        self.drawn_run(&cmd);
    }

    pub fn wheel(&mut self, notches: f64) {
        self.screen_touched();
        if self.swin.open {
            if self.popup_wheel(notches) {
                return;
            }
            return crate::settings_window::wheel(self, notches);
        }
        if self.popup.is_none() && self.code_wheel(notches) {
            return;
        }
        if self.popup_wheel(notches) {
            return;
        }
        if self.strip_wheel(notches) {
            return;
        }
        if crate::panels::wheel(self, notches) {
            return;
        }
        if self.mouse.0 < self.tree_w() && self.mouse.1 >= self.bar_h() {
            return self.tree_wheel(notches);
        }
        let panel = self.mouse.1 < self.ribbon_drawn_h() || self.mouse.0 < self.tree_w();
        let cursor = Some(self.mouse).filter(|_| !panel && self.set.n("view.zoom_to_cursor") != 0.0);
        let factor = (1.0 + self.set.n("view.zoom_percent") / 100.0).powf(notches);
        self.view.zoom_by(factor, self.limits(), cursor, self.size.0, self.size.1);
        // the step of a drag follows the zoom at once
        if self.mv.drag {
            self.move_drag(self.mouse);
        }
    }

    fn enter(&mut self) {
        if self.typed.is_empty() {
            return;
        }
        let v = std::mem::take(&mut self.typed);
        if let (Tool::Hex, Some(p)) = (self.tool, self.pending.first().copied()) {
            let n = self.set.n("sketch.polygon_sides").max(3.0);
            self.pending.clear();
            self.drawn_run(&format!("ngon at {} {} sides {n} across {v} turn {}", p[0], p[1], 180.0 / n));
            return;
        }
        if let (Tool::Angle, Some(p)) = (self.tool, self.pending.first().copied()) {
            if let Some(d) = v.parse::<f64>().ok().and_then(|a| self.helper_direction(a)) {
                self.run(&format!("aux at {} {} dir {} {}", p[0], p[1], d[0], d[1]));
            }
            self.pending.clear();
            return;
        }
        match self.sel {
            // (a line that exists has no length to type: this program knows no sizes that hold, only shifts)
            Sel::Line(_) | Sel::Size(_) => {
                self.note = String::from("! a drawn line takes no typed length: drag it, or Move with a typed way; what hangs on it changes its size");
                false
            }
            Sel::End(..) => {
                self.note = String::from("! a corner is picked, and it has no size: drag the corner, or Move with a typed way");
                false
            }
            Sel::Circle(i) | Sel::Dia(i) => self.run(&format!("dia circle {i} diameter {v}")),
            Sel::None => self.typed_height(&v),
        };
    }

    // a typed number with no line and no circle selected: the way of a chosen face, else the height of the open sketch
    fn typed_height(&mut self, v: &str) -> bool {
        match () {
            () if self.typed_on_face(v) => true,
            () if !self.project.sketch_open() => {
                self.note = String::from("! no sketch is open: click a flat face and type how far it moves, or double click a sketch in the tree to pull it");
                false
            }
            () => self.extrude(v),
        }
    }

    fn extrude(&mut self, height: &str) -> bool {
        let ok = self.run(&format!("extrude height {height}"));
        if ok {
            self.mode = Mode::Model;
            self.tool = Tool::Select;
            self.pending.clear();
            self.close_pulled();
        }
        ok
    }

    /// the lines and circles that are selected (the one clicked and those added with Shift)
    pub(crate) fn selected_things(&self) -> Vec<Sel> {
        match self.sel {
            Sel::None => vec![],
            first => std::iter::once(first).chain(self.sel_more.iter().copied()).collect(),
        }
    }

    pub(crate) fn is_selected(&self, t: Sel) -> bool {
        self.sel != Sel::None && (self.sel == t || self.sel_more.contains(&t))
    }

    /// the key and the button Auxiliary: selected lines and circles become auxiliary (all of
    /// them real again when every one of them is auxiliary already); with nothing selected the
    /// drawing mode is switched
    pub(crate) fn aux_toggle(&mut self) {
        let things = self.selected_things();
        if self.mode == Mode::Sketch && !things.is_empty() {
            let (mut lines, mut circles) = (vec![], vec![]);
            for t in &things {
                match t {
                    Sel::Line(i) if self.sketch_doc().line_there(*i) => lines.push(*i),
                    Sel::Circle(i) if self.sketch_doc().circle_there(*i) => circles.push(*i),
                    _ => {}
                }
            }
            let all_aux = lines.iter().all(|i| self.sketch_doc().line_aux(*i)) && circles.iter().all(|i| self.sketch_doc().circle_aux(*i));
            let word = if all_aux { "off" } else { "on" };
            let join = |v: &[usize]| v.iter().map(|i| i.to_string()).collect::<Vec<_>>().join(",");
            if !lines.is_empty() {
                self.run(&format!("aux lines {} {word}", join(&lines)));
            }
            if !circles.is_empty() {
                self.run(&format!("aux circles {} {word}", join(&circles)));
            }
            return;
        }
        self.run(&format!("aux mode {}", if self.aux_mode { "off" } else { "on" }));
    }

    /// back to the 3D view with the tool Select (a new part was made)
    pub(crate) fn model_select(&mut self) {
        self.mode = Mode::Model;
        self.tool(Tool::Select);
    }

    pub(crate) fn tool(&mut self, t: Tool) {
        // a drag that runs is written down, whatever ends the tool
        self.move_drop();
        // (and a chain that is drawn is kept, open: chain.rs)
        self.line_kept();
        if t == Tool::Move && !self.move_open() {
            crate::panels::leave(self);
        }
        self.tool = t;
        if t == Tool::Move {
            self.mv.axis = None;
            self.move_begin();
        }
        self.carry = None;
        self.base = None;
        self.measure_from = None;
        self.angle_clear(false);
        self.pending.clear();
        self.sel = Sel::None;
        self.sel_more.clear();
        self.typed.clear();
    }

    // a new sketch on the selected flat face; what is pulled from it is a part of its own
    fn sketch_on_face(&mut self) {
        let Some(f) = self.face.and_then(|(node, tri)| self.face_frame(node, tri)) else {
            self.note = String::from("! click a flat face of a body first");
            return;
        };
        let n: Vec<String> = [f.o, f.u, f.v, f.n].iter().flatten().map(|v| format!("{v}")).collect();
        if self.run(&self.sketch_line(&format!("sketch {}", crate::pairs::frame_text(&n)))) {
            self.sketch_begun(Tool::Rect);
        }
    }

    /// a key: an action letter (settings.rs), a digit, '.', '\n' enter, '\x08' backspace,
    /// '\x1b' escape
    pub fn key(&mut self, c: char) {
        if crate::building::key(self, c) {
            return;
        }
        self.tip_off = self.tip_spot();
        self.notice.clear();
        // a key ends a playing animation and does nothing else
        if crate::addons::sheet::unfold_play::finish(self) {
            return;
        }
        if self.swin.open {
            // Esc closes a list that was opened from the settings window first
            if self.popup.is_some() {
                if c == '\x1b' {
                    self.popup = None;
                }
                return;
            }
            return crate::settings_window::key(self, c);
        }
        // the row editor and the question of a table list, F1 and the help box
        if self.overlay_key(c) {
            return;
        }
        // the command line has every key while it is open
        if self.cline_key(c) {
            return;
        }
        // Esc hides the buttons of a folded ribbon that were shown over the view
        if c == '\x1b' && self.ribbon_pop {
            self.ribbon_pop = false;
            return;
        }
        // a button of the ribbon file with a command of its own
        if crate::ribbon::run_key(self, c) {
            return;
        }
        if self.popup.take().is_some() && c == '\x1b' {
            return;
        }
        if let Some((what, typed)) = self.asking.take() {
            match c {
                '\n' if !typed.trim().is_empty() => self.asked(what, typed.trim()),
                '\x08' => {
                    let typed = typed[..typed.len().saturating_sub(1)].to_string();
                    self.note = format!("name: {typed}_   (Enter saves, Esc cancels)");
                    self.asking = Some((what, typed));
                }
                '\n' | '\x1b' => self.note = String::from("cancelled"),
                _ => self.asking = Some((what, typed)),
            }
            return;
        }
        if let Some((node, name)) = self.naming.take() {
            match c {
                '\n' if !name.trim().is_empty() => {
                    // in quotes, so that every word of it is part of the name; a quote in it is
                    // left for the command to refuse
                    let name = name.trim();
                    let name = if name.contains('"') { name.to_string() } else { format!("\"{name}\"") };
                    self.run(&format!("rename row {} to {name}", self.project.name_of(node)));
                }
                '\x08' => self.naming = Some((node, name[..name.len().saturating_sub(1)].to_string())),
                '\n' | '\x1b' => {}
                _ => self.naming = Some((node, name)),
            }
            return;
        }
        // a key of a tool of an add-on that is switched off
        if let Some(line) = crate::addons::refused_key(self, c) {
            self.note = line;
            return;
        }
        (self.menu, self.tools_menu) = (None, None);
        if self.hold_key(c) {
            return;
        }
        // the tool panels: the button that opens one, and every key for the open one (panels.rs)
        if crate::panels::key(self, c) {
            return;
        }
        if crate::addons::sheet::unfold_play::key(self, c) {
            return;
        }
        if self.draw_key(c) || self.spline_key(c) {
            return;
        }
        let sketch = self.mode == Mode::Sketch;
        match c {
            '0'..='9' | '.' => self.typed.push(c),
            // a face moves either way
            '-' if self.typed.is_empty() && !self.chosen.faces.is_empty() && self.mode == Mode::Model => self.typed.push(c),
            '\x08' => {
                self.typed.pop();
            }
            '\n' => self.enter(),
            '\x1b' => {
                if !self.typed.is_empty() {
                    self.typed.clear();
                } else if self.tool != Tool::Select {
                    self.tool(Tool::Select);
                } else {
                    self.region_let_go();
                    self.sel = Sel::None;
                    (self.face, self.chosen.faces) = (None, vec![]);
                    self.picked = None;
                    self.picks.clear();
                    self.note = String::from("nothing selected");
                    self.measured = None;
                    self.angle_clear(true);
                }
            }
            '\t' => {
                self.mode = if sketch { Mode::Model } else { Mode::Sketch };
                self.tool(Tool::Select);
            }
            '\u{e020}' => self.aux_toggle(),
            '\u{e021}' => self.angle_tool(),
            'g' => self.grid = !self.grid,
            'b' => self.snapping = !self.snapping,
            'm' => {
                self.mode = Mode::Model;
                self.tool(Tool::Measure);
                self.measured = None;
                self.note = String::from("measure: click an edge (its middle or center is taken), then a face");
            }
            'v' | 'l' | 'r' | 'c' | 'y' | 'q' | 'w' | 't' | crate::drawing::MARK_KEY | crate::curve_tool::SPLINE_KEY => {
                self.mode = Mode::Sketch;
                self.tool(match c {
                    'y' => Tool::Hex,
                    'q' => Tool::Parallel,
                    'w' => Tool::Square,
                    't' => Tool::Angle,
                    'l' => Tool::Line,
                    'r' => Tool::Rect,
                    'c' => Tool::Circle,
                    crate::drawing::MARK_KEY => Tool::Mark,
                    crate::curve_tool::SPLINE_KEY => Tool::Spline,
                    _ => Tool::Select,
                });
            }
            'n' => {
                if self.project.sketch_open() {
                    self.run("clear");
                }
                self.mode = Mode::Sketch;
                self.tool(Tool::Rect);
            }
            'p' => {
                if self.run("part") {
                    self.picked = Some(self.project.part);
                }
            }
            'a' => {
                self.run("assembly");
            }
            // other actions only an add-on knows
            c if crate::addons::key(self, c) => {}
            c if self.more_key(c) => {}
            'o' => self.sketch_on_face(),
            'k' => self.new_project(),
            // File: open a project, save it under a name, save and insert single parts
            '[' if self.wants_file(What::Open) => {}
            '\u{e038}' if self.wants_file(What::OpenStep) => {}
            '\u{e0c4}' if self.wants_file(What::OpenMesh) => {}
            '\u{e0c4}' => self.mesh_list(),
            '\u{e0ca}' if self.wants_file(What::OpenMeshPart) => {}
            '\u{e0ca}' => self.mesh_part_list(),
            '}' if self.wants_file(What::Insert) => {}
            '[' => {
                let mut items = self.files_in("projects", &crate::fullfile::PROJECTS[..3]);
                items.extend(self.files_in("examples", &crate::fullfile::PROJECTS).into_iter().map(|e| format!("examples: {e}")));
                self.popup_open("open", items);
            }
            '\u{e010}' => crate::settings_window::open(self),
            '\u{e005}' => {
                let items = vec![String::from("In the plane XY (the plane of symmetry)"), String::from("In the plane XZ"), String::from("In the plane YZ"), String::from("Mirror off: as it was made")];
                self.popup_open("mirror", items);
            }
            '\u{e004}' => {
                self.asking = Some(("flange", String::new()));
                self.note = String::from("flange: type side angle height [rim] and press Enter, for example 3 60 250 50 (the sides of the outline count from 0 in the order they were drawn; 3 off takes it away)");
            }
            '{' if self.part_doc().vase.is_some() => self.note = String::from("! a vase is saved with the project, as STEP or as STL; the command vase.list says the line that makes it again"),
            '{' if self.part_doc().gear.is_some() => self.note = String::from("! a gear is saved with the project, as STEP or as STL; the command gears.list says the line that makes it again"),
            '{' if self.part_doc().read.as_ref().is_some_and(|r| r.file.starts_with("recognised ")) => self.note = String::from("! a part made of a mesh is saved with the project (Save as: the body is in the file, the STL file is not needed), as STEP or as STL"),
            '{' if self.part_doc().read.is_some() => self.note = String::from("! a part read from a STEP file is saved with Save STEP; Save part writes the commands of a part, and this one is not made of commands"),
            '{' if !self.project.has_part() => self.note = String::from("! no part is active: there is nothing to save"),
            ']' if self.wants_file(What::SaveProject) => {}
            '{' if self.wants_file(What::SavePart) => {}
            ']' | '{' => {
                self.asking = Some((if c == ']' { "save" } else { "part" }, String::new()));
                self.note = format!("type a name for the {} and press Enter (it goes into the folder {} beside the program)", if c == ']' { "project" } else { "active part (the lines of its history)" }, if c == ']' { "projects" } else { "parts" });
            }
            '\u{e038}' => self.step_list(),
            '}' => {
                let items = self.files_in("parts", &[".cadaster-part"]);
                self.popup_open("insert", items);
            }
            c @ ('\u{e001}' | '\u{e002}' | '\u{e003}') => {
                let word = ["xy", "yz", "xz"][c as usize - 0xe001];
                let at = self.project.at();
                if at >= self.project.nodes.len() {
                    self.note = String::from("! there is no sketch to lay: the buttons XY, XZ, YZ make one");
                    return;
                }
                if self.run(&format!("lay plane {word} row {}", self.project.name_of(at))) {
                    // the view follows the sketch while it is drawn in
                    if self.mode == Mode::Sketch {
                        let f = self.sketch_frame();
                        self.view.look_at(&f);
                    }
                    self.fit();
                }
            }
            '~' => {
                let next = if self.set.s("view.theme") == "light" { "dark" } else { "light" };
                let dir = self.folder();
                self.note = match self.set.put(&dir, "view.theme", next) {
                    Ok(()) => format!("{next} theme (view.theme in settings-interface.lua)"),
                    Err(e) => format!("! {next} theme for this run only: {e}"),
                };
            }
            c @ ('\u{e03a}' | '\u{e03b}' | '\u{e03c}') => self.new_sketch(["On plane XY", "On plane XZ", "On plane YZ"][c as usize - 0xe03a]),
            '+' => {
                let mut items = vec![String::from("On plane XY (origin)"), String::from("On plane XZ (origin)"), String::from("On plane YZ (origin)")];
                if self.face.is_some_and(|f| self.face_frame(f.0, f.1).is_some()) {
                    items.extend([String::from("Add to this part: sketch on the selected face"), String::from("Cut into this part: sketch on the selected face"), String::from("On the selected face (parts of their own)")]);
                }
                if self.face.is_some_and(|f| self.thread_at(f.0, f.1).is_some()) {
                    items.push(String::from("Through the axis of the selected cylinder (with section)"));
                }
                self.popup_open("sketch", items);
            }
            'W' => {
                let mut items = vec![String::from("(no material)")];
                items.extend(self.lib.materials.iter().map(|m| m.name.clone()));
                self.popup_open("material", items);
            }
            // cut, fuse, common: the first selected part is changed by the last
            'C' | 'F' | 'M' => {
                let rows: Vec<usize> = self.picks.iter().map(|i| self.project.owner(*i)).collect();
                match (rows.first(), rows.last()) {
                    (Some(a), Some(b)) if a != b && rows.len() == 2 => {
                        let (a, b) = (self.project.name_of(*a), self.project.name_of(*b));
                        let keeps = if self.applies() { " apply" } else { "" };
                        let ok = self.run(&match c {
                            'C' => format!("cut row {a} by {b}{keeps}"),
                            'F' => format!("fuse row {a} with {b}{keeps}"),
                            _ => format!("common row {a} with {b}{keeps}"),
                        });
                        if ok {
                            self.forget();
                        }
                    }
                    _ => self.note = String::from("! select two parts first (click one, Shift+click the other): the first is changed by the second"),
                }
            }
            '`' => {
                match self.picked.or(Some(self.project.part)).filter(|n| *n < self.project.nodes.len()) {
                    Some(n) => {
                        self.run(&format!("sheet.flat row {}", self.project.name_of(n)));
                    }
                    None => self.note = String::from("! select a bent sheet or a tray first"),
                }
            }
            '(' => {
                let on = !self.project.detail.holes;
                self.run_quiet(&format!("detail holes {}", if on { "on" } else { "off" }));
            }
            ')' => {
                let on = !self.project.detail.sinks;
                self.run_quiet(&format!("detail sinks {}", if on { "on" } else { "off" }));
            }
            '_' => {
                let wide = if self.project.detail.chamfer > 0.0 { 0.0 } else { Some(self.set.n("detail.hole_chamfer_mm")).filter(|c| *c > 0.0).unwrap_or(0.5) };
                self.run_quiet(&format!("detail chamfer {wide}"));
            }
            '$' => {
                match self.picked.or(Some(self.project.part)).filter(|n| *n < self.project.nodes.len()) {
                    Some(node) if self.wants_file(What::SaveStl(Some(node))) => {}
                    Some(node) => {
                        self.save_stl(Some(node), None, false);
                    }
                    None => self.note = String::from("! there is nothing to save"),
                }
            }
            'z' => {
                self.run("undo");
                self.forget();
            }
            '\x7f' if self.delete_drawn() => {}
            '\x7f' => {
                if self.delete_picked() || self.delete_chosen() {
                    // faces first; a part goes when it was picked in the tree
                } else if self.mode == Mode::Sketch && self.picks.is_empty() && self.picked.is_some() {
                    // (the row of the sketch that is drawn in is marked too: it does not go by a key meant for a line)
                    self.note = String::from("! nothing is picked in this sketch: click a line or drag a frame round some, then Delete; to delete the whole sketch click its row in the tree first");
                } else if let Some(n) = self.picked {
                    self.delete(n);
                } else {
                    self.note = String::from("! nothing is selected: click a face of a body (Ctrl adds more, Ctrl and a drag draws a frame round them), or a row of the tree, then Delete");
                }
            }
            's' => match self.picked.or(Some(self.project.part)).filter(|n| *n < self.project.nodes.len()) {
                Some(node) => self.save(node),
                None => self.note = String::from("! there is nothing to save"),
            },
            'f' => {
                self.view_before = Some(self.view.clone());
                let f = self.sketch_frame();
                self.view.look_at(&f);
            }
            '!' => {
                self.run("section switch");
            }
            'h' | 'x' => {
                self.view_before = Some(self.view.clone());
                if c == 'h' { self.corner() } else { self.fit() }
            }
            '\u{e030}' => {
                self.run("copy");
            }
            '\u{e031}' => {
                self.run("instance");
            }
            '\u{e032}' => {
                self.run("hide");
            }
            '\u{e033}' => {
                self.run("show");
            }
            '\u{e034}' => {
                self.run("ribbon less switch");
            }
            '\u{e035}' => {
                self.run("ribbon fold switch");
            }
            '\u{e036}' => {
                self.run("view full switch");
            }
            '\u{e039}' => {
                self.seams_word("switch");
            }
            '\u{e03d}' => self.mesh_lines_next(),
            '\u{e037}' => self.note = String::from("shaded with edges: the only look of the view today (Render is not built yet)"),
            c if self.show_key(c) => {}
            _ => {}
        }
    }

    // STEP files next to the program: a part as <name>.step with <name>.txt (the commands
    // that made it), an assembly as one file per part in it
    // one STEP file with every part at its place: an assembly row, or the whole project
    /// how the export turns the world: from the up axis of the project to export.up_axis
    pub(crate) fn export_turn(&self) -> crate::project::Turn {
        self.project.export_turn(if self.set.s("export.up_axis").trim().eq_ignore_ascii_case("z") { 'z' } else if self.set.s("export.up_axis").trim().eq_ignore_ascii_case("y") { 'y' } else { self.project.up })
    }

    pub(crate) fn stl_options(&self) -> crate::stl::Options {
        crate::stl::Options { chord: crate::stl_ask::deviation(&self.set), angle: self.set.n("stl.angle_deg").max(0.0), threads: self.set.n("stl.fastener_threads") != 0.0, clearance: self.set.n("stl.thread_clearance_mm"), turn: self.export_turn(), without: self.not_exported(), vase_net: self.set.s("stl.vase_mesh").trim() != "faces", edge: self.set.n("stl.edge_mm").max(0.0), even_flats: self.set.s("stl.flat_faces").trim() != "plain", regular: self.set.s("stl.mesh").trim() != "faces", grade: self.set.n("stl.grade"), placed: self.stl_placed() }
    }

    /// writes an STL: the row alone, or with None the whole project; next to the program or to the path given (stl.rs)
    pub(crate) fn save_stl(&mut self, node: Option<usize>, path: Option<&str>, anyway: bool) -> bool {
        self.save_stl_posed(node, path, anyway, None)
    }

    // what is said beside a file that is written with a part that is not cut as it should be; None: it is not written, the note
    // says why
    pub(crate) fn may_export(&mut self, node: Option<usize>, anyway: bool) -> Option<String> {
        match self.export_gate(node, anyway) {
            Ok(w) => Some(self.left_out(node).map_or(String::new(), |l| format!("; {l}")) + &w.map_or(String::new(), |w| format!("   ! {w}"))),
            Err(e) => {
                self.note = format!("! not saved: {e}");
                None
            }
        }
    }

    fn save_all(&mut self, node: Option<usize>) {
        let Some(warning) = self.may_export(node, false) else { return };
        let dir = self.folder();
        let _ = std::fs::create_dir_all(crate::places::exports(&dir));
        let name = node.map_or(String::from("Project"), |n| self.project.nodes[n].name.clone());
        let file = plain_file_name(&name);
        self.note = match crate::stepasm::write(&self.project, &self.lib, &self.set, node, &name, &self.export_turn()).and_then(|text| std::fs::write(crate::places::export_file(&dir, &format!("{file}.step")), text).map_err(|e| e.to_string())) {
            Ok(()) => format!("saved {file}.step in {}: one file, every part at its place{warning}", crate::places::exports(&dir).display()),
            Err(e) => format!("! not saved: {e}"),
        };
        self.say_thread(node, false);
    }

    /// one STEP file where the person wants it: a part alone, an assembly or the whole project (stl.rs)
    pub(crate) fn save_step_to(&mut self, node: Option<usize>, path: &std::path::Path) {
        self.save_step_any(node, path, false);
    }

    fn save(&mut self, node: usize) {
        if self.wants_file(What::SaveStep(Some(node))) {
            return;
        }
        if matches!(self.project.nodes[node].kind, Kind::Assembly | Kind::Array(_)) {
            return self.save_all(Some(node));
        }
        let node = self.project.leader(node);
        let Some(warning) = self.may_export(Some(node), false) else { return };
        let dir = self.folder();
        let _ = std::fs::create_dir_all(crate::places::exports(&dir));
        let clean = plain_file_name;
        let front = match self.project.nodes[node].kind {
            Kind::Assembly => format!("{}-", clean(&self.project.nodes[node].name)),
            _ => String::new(),
        };
        let (mut made, mut skipped) = (vec![], 0);
        for i in self.project.parts_in(node) {
            let called = self.project.nodes[i].name.clone();
            let Some(text) = crate::step_paint::step_text(&self.project, i, &self.lib, &self.set, &called) else {
                skipped += 1;
                continue;
            };
            let name = format!("{front}{}", clean(&called));
            let done = std::fs::write(crate::places::export_file(&dir, &format!("{name}.step")), text.as_bytes()).and_then(|_| std::fs::write(crate::places::export_file(&dir, &format!("{name}.txt")), self.project.part_lines(i).join("\n")));
            if let Err(e) = done {
                self.note = format!("! not saved: {e}");
                return;
            }
            made.push(format!("{name}.step"));
        }
        let warning = if made.is_empty() { String::new() } else { warning };
        self.note = match (made.is_empty(), skipped) {
            (true, _) => String::from("! nothing to save: no body here yet (Extrude first)"),
            (false, 0) => format!("saved {} in {}", made.join(", "), crate::places::exports(&dir).display()),
            (false, n) => format!("saved {} in {}; {n} without a body skipped", made.join(", "), crate::places::exports(&dir).display()),
        } + &warning;
        self.say_thread(Some(node), false);
    }

    /// commands split by ';': those of the project, and for tests: size w h, click x y,
    /// drag x y x y, rdrag, mdrag, wheel n, type text, move x y,
    /// key <l|enter|tab|esc|back|...>, shot file.ppm, step file.step
    pub fn script(&mut self, text: &str) -> Result<(), String> {
        use crate::answers::Refused;
        // (commands space:verb { ... }: verbs_files.rs)
        if crate::verbs_files::is_new(text) {
            return self.script_new(text);
        }
        for cmd in crate::pairs::commands_of(text).into_iter().map(str::trim).filter(|c| !c.is_empty()) {
            let (done, said) = self.answered(|a| a.script_line(cmd));
            let said = match &done { Err(e) => format!("! {}", e.trim_start_matches("! ")), _ => said };
            println!("{cmd} -> {said}");
            if said.starts_with('!') {
                self.refused.push(format!("{cmd} -> {said}"));
                if self.refusals == Some(Refused::Stop) || (self.scripts_stop && self.on_refusal() == Refused::Stop) {
                    return Err(done.err().unwrap_or_else(|| said.trim_start_matches("! ").to_string()));
                }
            }
            done?;
        }
        Ok(())
    }

    // one line of a script; Err: the script ends here (a number, a file)
    pub(crate) fn script_line(&mut self, cmd: &str) -> Result<(), String> {
        let w: Vec<&str> = cmd.split_whitespace().collect();
        let n = |i: usize| w.get(i).and_then(|s| s.parse::<f64>().ok()).ok_or(format!("{cmd}: a number is missing"));
        match w[0] {
            "size" => self.sized(n(1)? as usize, n(2)? as usize),
            // the mouse moves to x y; with names it is the command of the tree
            "move" if w.len() == 3 && w[1].parse::<f64>().is_ok() && w[2].parse::<f64>().is_ok() => {
                self.moved(n(1)?, n(2)?);
            }
            "click" => {
                self.moved(n(1)?, n(2)?);
                self.press(n(1)?, n(2)?, "left");
                self.release("left");
            }
            "rclick" => {
                self.moved(n(1)?, n(2)?);
                self.press(n(1)?, n(2)?, "right");
                self.release("right");
            }
            "dclick" => {
                self.moved(n(1)?, n(2)?);
                self.double(n(1)?, n(2)?);
            }
            "drag" | "rdrag" | "mdrag" => {
                let b = ["left", "right", "middle"][["drag", "rdrag", "mdrag"].iter().position(|k| *k == w[0]).unwrap_or(0)];
                self.moved(n(1)?, n(2)?);
                self.press(n(1)?, n(2)?, b);
                self.moved(n(3)?, n(4)?);
                self.release(b);
            }
            // files: this run reads and writes the settings and library files of the folder
            // of the program (without it a run uses the built-in values and no files)
            "files" if w.len() == 1 => {
                let dir = self.folder();
                let moved = crate::places::start(&dir);
                self.set = Settings::load(&dir);
                self.lib = Library::load(&dir, &self.set);
                let numbers = crate::numbers_file::load(&dir);
                let numbers = numbers.into_iter().chain(crate::gui_numbers::load(&dir)).next();
                self.swin.files = true;
                self.clock.first = crate::about::first_start(&dir, self.clock.today());
                self.note = self.set.problem.clone().or(self.lib.problem.clone()).or(numbers).map(|p| format!("! {p}")).unwrap_or_default();
                crate::icons::load_files(self);
                crate::ribbon::load_files(self);
                crate::ribbon::add_note(self, crate::addons::data::problems());
                let text = crate::places::moved_note(&moved);
                if !text.is_empty() {
                    self.note = if self.note.is_empty() { text } else { format!("{} | {text}", self.note) };
                }
            }
            // icons dump f.lua: every built-in picture in the format of settings\icons.lua
            "icons" if w.get(1) == Some(&"dump") => {
                let file = crate::pairs::bare_file(cmd, 2)?;
                let r = std::fs::write(&file, crate::icons::dump_text());
                self.note = r.map_or_else(|e| format!("! {e}"), |_| format!("icons written to {file}"));
            }
            // icons sheet <folder>: the contact sheets of all pictures (dark, light, black on white)
            "icons" if w.get(1) == Some(&"sheet") => {
                let names = crate::icons_sheet::write_all(self, &crate::pairs::bare_file(cmd, 2)?)?;
                self.note = format!("{} pages: {}", names.len(), names.join(" "));
            }
            // anim ...: the unfolding animation (addons/sheet/unfold_play.rs)
            "anim" => crate::addons::sheet::unfold_play::script(self, &w)?,
            // shift on | off: the shift key is held (for clicks with Shift in scripts)
            "shift" => self.shift = w.get(1) != Some(&"off"),
            "ctrl" => self.ctrl = w.get(1) != Some(&"off"),
            "wheel" => self.wheel(n(1)?),
            "type" => self.text(&w[1..].join(" ")),
            "key" => {
                let k = *w.get(1).ok_or("key: which one")?;
                self.key(match k {
                    "enter" => '\n',
                    "tab" => '\t',
                    "esc" => '\x1b',
                    "back" => '\x08',
                    "f1" => crate::panel_head::HELP_KEY,
                    "up" => crate::command_line::UP,
                    "down" => crate::command_line::DOWN,
                    "left" => crate::command_line::LEFT,
                    "right" => crate::command_line::RIGHT,
                    // u+e004: a key by its number (the buttons that have no letter)
                    _ if k.starts_with("u+") => u32::from_str_radix(&k[2..], 16).ok().and_then(char::from_u32).ok_or("key: u+ needs a hex number")?,
                    _ => k.chars().next().unwrap_or(' '),
                });
            }
            // log: every command of the project so far, one per line (tests)
            "log" => {
                self.note = self.project.recipe().iter().map(|l| crate::verbs_files::said(l, &self.set)).collect::<Vec<_>>().join("\n");
            }
            "shot" => {
                let file = crate::pairs::bare_file(cmd, 1)?;
                let since = std::time::Instant::now();
                self.screen_now(&self.view, self.size);
                let c = self.frame();
                crate::screen::told("picture with the meshes it lacked", &c, since);
                let mut px = vec![0u32; c.w * c.h];
                soft::paint(&c, &mut px);
                let mut out = format!("P6 {} {} 255\n", c.w, c.h).into_bytes();
                px.iter().for_each(|p| out.extend_from_slice(&[(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
                std::fs::write(&file, out).map_err(|e| format!("{file}: {e}"))?;
                self.note = format!("saved {file}, {} x {}", c.w, c.h);
            }
            "stepall" => {
                let file = crate::pairs::file_of(cmd)?;
                let failed = self.export_gate(None, crate::pairs::has_word(cmd, "anyway"))?;
                let left = self.left_out(None);
                let text = crate::stepasm::write(&self.project, &self.lib, &self.set, None, "Project", &self.export_turn()).map_err(|e| left.as_ref().map_or(e.clone(), |l| format!("{e}; {l}")))?;
                std::fs::write(&file, &text).map_err(|e| format!("{file}: {e}"))?;
                self.note = crate::export_said::step(&file, "every part that is shown", &text) + &left.map_or(String::new(), |l| format!("; {l}")) + &failed.map_or(String::new(), |w| format!("   ! {w}"));
                self.say_thread(None, false);
            }
            "stlall" => {
                let file = crate::pairs::file_of(cmd)?;
                if !self.save_stl(None, Some(&file), crate::pairs::has_word(cmd, "anyway")) {
                    return Err(self.note.clone());
                }
            }
            // one row: the one named, else the selected one (not the active part)
            "stl" | "step" => {
                let (file, row) = crate::pairs::file_and_row(cmd, &self.selected_labels())?;
                let node = self.project.find(&row)?;
                let anyway = crate::pairs::has_word(cmd, "anyway");
                if w[0] == "stl" {
                    let placed = crate::pairs::pose_of(cmd)?;
                    if !self.save_stl_posed(Some(node), Some(&file), anyway, placed) {
                        return Err(self.note.clone());
                    }
                } else {
                    let node = self.project.leader(node);
                    let warning = self.export_gate(Some(node), anyway)?;
                    let text = crate::step_paint::step_text(&self.project, node, &self.lib, &self.set, &self.project.nodes[node].name).ok_or("step: the row has no body")?;
                    std::fs::write(&file, &text).map_err(|e| format!("{file}: {e}"))?;
                    self.note = crate::export_said::step(&file, &self.project.nodes[node].name, &text) + &warning.map_or(String::new(), |w| format!("   ! {w}"));
                    self.say_thread(Some(node), false);
                }
            }
            // a value of the look that is wrong stops the script
            "set" if w.len() >= 3 && crate::look::check(w[1], "").is_some() => {
                self.scripted = true;
                let ok = self.run(cmd);
                self.scripted = false;
                if !ok {
                    return Err(self.note.clone());
                }
            }
            _ => {
                self.scripted = true;
                self.run(cmd);
                self.scripted = false;
            }
        }
        Ok(())
    }
}
