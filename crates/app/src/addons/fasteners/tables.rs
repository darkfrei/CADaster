// the two files of the fasteners library (sizes of the parts, metric threads) and their tables.
// Files: addons\fasteners\fasteners-metric.lua and thread-metric.lua, LuaML, one row per line.
use crate::addons::library::{self, SizeTable, SIZE_FILE};
use crate::doc::short;
use crate::library::Library;
use crate::library_edit::{cell, f, Field as FileField, FieldKind, FileTable, Kind};
use crate::tables::{field, num_cell, Field, TableImpl};

const SIZE_TEXT: &str = "\
--[[
  CADaster library: metric fasteners.
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per thread size, numbers in mm; a size that lacks a group of numbers does not
  have that part. The pitch comes from thread-metric.lua.
    size                                the nominal thread diameter (20 = M20)
    across_flats, head_height           hexagon bolt, ISO 4017 / 4014 (DIN 933 has 17, 19,
                                        22 across flats for M10, M12, M14)
    nut_height                          hexagon nut, ISO 4032
    washer_inside, _outside, _thickness plain washer, ISO 7089
    thick_washer_outside, _thickness    thick washer, DIN 7349 (same hole as the plain one)
    hole                                the hole a screw gets in other parts, ISO 273 medium
    countersunk_head, _socket, _socket_depth   countersunk screw with hexagon socket,
                                        ISO 10642 (the head diameter is the theoretical
                                        one, the sharp cone of 90 degrees)
    countersink                         its countersink in the part, DIN 74 form F
    cap_head, cap_head_height, cap_socket, cap_socket_depth   socket head cap screw, ISO 4762
    counterbore, counterbore_depth      its counterbore, DIN 974-1 series 1
    stud_collar, stud_collar_height     weld stud for drawn arc welding, ISO 13918 type PD,
    stud_thread_from                    as it stands after welding: the weld collar on the
                                        sheet and the height where the thread begins.
                                        Stock lengths (M12): 25 30 35 40 45 50 60 70.
    stud_pt_flange, _height             weld stud with tip ignition, ISO 13918 type PT (M3 to M8)

  Where the numbers come from: docs/research-fasteners.md (2026-12-20). Supplier
  catalogues and standard previews, most values in two sources; the standards themselves
  were not read. One source only or in doubt: M14 head height 8.8, M3 counterbore 6.5,
  M14 counterbore, the M20 stud, all PT flanges but M3, the PT flange height (0.7 to 1.4).
  DIN 7349 M4 and M10: one supplier table gives thickness 2 and hole 11.

  In the program:  fasteners.bolt size M20 length 60    fasteners.nut size M20
                   fasteners.washer size M20 thick      fasteners.countersunk size M6 length 20
                   fasteners.capscrew size M6 length 16
                   fasteners.stud size M12 length 30    fasteners.stud size M6 length 20 pt
]]

fasteners = {
  { size = 3, across_flats = 5.5, head_height = 2, nut_height = 2.4, washer_inside = 3.2, washer_outside = 7, washer_thickness = 0.5, hole = 3.4, thick_washer_outside = 9, thick_washer_thickness = 1, countersunk_head = 6.72, countersunk_socket = 2, countersunk_socket_depth = 1.1, countersink = 6.9, cap_head = 5.5, cap_head_height = 3, cap_socket = 2.5, cap_socket_depth = 1.3, counterbore = 6.5, counterbore_depth = 3.4, stud_pt_flange = 4.5, stud_pt_flange_height = 1 },
  { size = 4, across_flats = 7, head_height = 2.8, nut_height = 3.2, washer_inside = 4.3, washer_outside = 9, washer_thickness = 0.8, hole = 4.5, thick_washer_outside = 12, thick_washer_thickness = 1.6, countersunk_head = 8.96, countersunk_socket = 2.5, countersunk_socket_depth = 1.5, countersink = 9.2, cap_head = 7, cap_head_height = 4, cap_socket = 3, cap_socket_depth = 2, counterbore = 8, counterbore_depth = 4.4, stud_pt_flange = 5.5, stud_pt_flange_height = 1 },
  { size = 5, across_flats = 8, head_height = 3.5, nut_height = 4.7, washer_inside = 5.3, washer_outside = 10, washer_thickness = 1, hole = 5.5, thick_washer_outside = 15, thick_washer_thickness = 2, countersunk_head = 11.2, countersunk_socket = 3, countersunk_socket_depth = 1.9, countersink = 11.5, cap_head = 8.5, cap_head_height = 5, cap_socket = 4, cap_socket_depth = 2.5, counterbore = 10, counterbore_depth = 5.4, stud_pt_flange = 6.5, stud_pt_flange_height = 1 },
  { size = 6, across_flats = 10, head_height = 4, nut_height = 5.2, washer_inside = 6.4, washer_outside = 12, washer_thickness = 1.6, hole = 6.6, thick_washer_outside = 17, thick_washer_thickness = 3, countersunk_head = 13.44, countersunk_socket = 4, countersunk_socket_depth = 2.2, countersink = 13.7, cap_head = 10, cap_head_height = 6, cap_socket = 5, cap_socket_depth = 3, counterbore = 11, counterbore_depth = 6.4, stud_collar = 8.5, stud_collar_height = 3.5, stud_thread_from = 9, stud_pt_flange = 7.5, stud_pt_flange_height = 1 },
  { size = 8, across_flats = 13, head_height = 5.3, nut_height = 6.8, washer_inside = 8.4, washer_outside = 16, washer_thickness = 1.6, hole = 9, thick_washer_outside = 21, thick_washer_thickness = 4, countersunk_head = 17.92, countersunk_socket = 5, countersunk_socket_depth = 3, countersink = 18.3, cap_head = 13, cap_head_height = 8, cap_socket = 6, cap_socket_depth = 4, counterbore = 15, counterbore_depth = 8.6, stud_collar = 10, stud_collar_height = 3.5, stud_thread_from = 9, stud_pt_flange = 9.0, stud_pt_flange_height = 1 },
  { size = 10, across_flats = 16, head_height = 6.4, nut_height = 8.4, washer_inside = 10.5, washer_outside = 20, washer_thickness = 2, hole = 11, thick_washer_outside = 25, thick_washer_thickness = 4, countersunk_head = 22.4, countersunk_socket = 6, countersunk_socket_depth = 3.6, countersink = 22.7, cap_head = 16, cap_head_height = 10, cap_socket = 8, cap_socket_depth = 5, counterbore = 18, counterbore_depth = 10.6, stud_collar = 12.5, stud_collar_height = 4, stud_thread_from = 9.5 },
  { size = 12, across_flats = 18, head_height = 7.5, nut_height = 10.8, washer_inside = 13, washer_outside = 24, washer_thickness = 2.5, hole = 13.5, thick_washer_outside = 30, thick_washer_thickness = 6, countersunk_head = 26.88, countersunk_socket = 8, countersunk_socket_depth = 4.3, countersink = 27.2, cap_head = 18, cap_head_height = 12, cap_socket = 10, cap_socket_depth = 6, counterbore = 20, counterbore_depth = 12.6, stud_collar = 15.5, stud_collar_height = 4.5, stud_thread_from = 11.5 },
  { size = 14, across_flats = 21, head_height = 8.8, nut_height = 12.8, washer_inside = 15, washer_outside = 28, washer_thickness = 2.5, hole = 15.5, thick_washer_outside = 36, thick_washer_thickness = 6, cap_head = 21, cap_head_height = 14, cap_socket = 12, cap_socket_depth = 7, counterbore = 24, counterbore_depth = 14.6 },
  { size = 16, across_flats = 24, head_height = 10, nut_height = 14.8, washer_inside = 17, washer_outside = 30, washer_thickness = 3, hole = 17.5, thick_washer_outside = 40, thick_washer_thickness = 6, countersunk_head = 33.6, countersunk_socket = 10, countersunk_socket_depth = 4.8, countersink = 34.0, cap_head = 24, cap_head_height = 16, cap_socket = 14, cap_socket_depth = 8, counterbore = 26, counterbore_depth = 16.6, stud_collar = 19.5, stud_collar_height = 6, stud_thread_from = 13.5 },
  { size = 20, across_flats = 30, head_height = 12.5, nut_height = 18, washer_inside = 21, washer_outside = 37, washer_thickness = 3, hole = 22, thick_washer_outside = 44, thick_washer_thickness = 8, countersunk_head = 40.32, countersunk_socket = 12, countersunk_socket_depth = 5.6, countersink = 40.7, cap_head = 30, cap_head_height = 20, cap_socket = 17, cap_socket_depth = 10, counterbore = 33, counterbore_depth = 20.6, stud_collar = 24.5, stud_collar_height = 7, stud_thread_from = 15.5 },
  { size = 24, across_flats = 36, head_height = 15, nut_height = 21.5, washer_inside = 25, washer_outside = 44, washer_thickness = 4, hole = 26, thick_washer_outside = 50, thick_washer_thickness = 10, cap_head = 36, cap_head_height = 24, cap_socket = 19, cap_socket_depth = 12, counterbore = 40, counterbore_depth = 24.8 },
  { size = 30, across_flats = 46, head_height = 18.7, nut_height = 25.6, washer_inside = 31, washer_outside = 56, washer_thickness = 4, hole = 33, thick_washer_outside = 68, thick_washer_thickness = 10 },
}
";

const THREAD_TEXT: &str = "\
--[[
  CADaster library: metric threads (ISO coarse series).
  Format: LuaML (Lua syntax as data, nothing is run): https://github.com/darkfrei/LuaML

  One table per size: the nominal diameter and the pitch, in mm.
  A thread tag on a cylinder takes the row whose diameter is the diameter of the
  cylinder; on a hole the row whose core hole (diameter - pitch) is the diameter of the hole.
  Add fine threads as rows of their own, for example { diameter = 20, pitch = 1.5 }:
  the first row that fits is taken.
]]

threads = {
  { diameter = 1.6, pitch = 0.35 },
  { diameter = 2,   pitch = 0.4 },
  { diameter = 2.5, pitch = 0.45 },
  { diameter = 3,   pitch = 0.5 },
  { diameter = 4,   pitch = 0.7 },
  { diameter = 5,   pitch = 0.8 },
  { diameter = 6,   pitch = 1 },
  { diameter = 8,   pitch = 1.25 },
  { diameter = 10,  pitch = 1.5 },
  { diameter = 12,  pitch = 1.75 },
  { diameter = 14,  pitch = 2 },
  { diameter = 16,  pitch = 2 },
  { diameter = 18,  pitch = 2.5 },
  { diameter = 20,  pitch = 2.5 },
  { diameter = 22,  pitch = 2.5 },
  { diameter = 24,  pitch = 3 },
  { diameter = 27,  pitch = 3 },
  { diameter = 30,  pitch = 3.5 },
  { diameter = 36,  pitch = 4 },
  { diameter = 42,  pitch = 4.5 },
  { diameter = 48,  pitch = 5 },
}
";

const SIZE_FIELDS: &[FileField] = &[
    f("size", true, FieldKind::Num, "thread diameter, 20 = M20; needs a row in Threads"),
    f("across_flats", true, FieldKind::Num, "hexagon of bolt and nut"),
    f("head_height", true, FieldKind::Num, "bolt head"),
    f("nut_height", true, FieldKind::Num, ""),
    f("washer_inside", true, FieldKind::Num, ""),
    f("washer_outside", true, FieldKind::Num, ""),
    f("washer_thickness", true, FieldKind::Num, ""),
    f("hole", true, FieldKind::Num, "the hole a bolt gets"),
    f("thick_washer_outside", false, FieldKind::Num, "DIN 7349"),
    f("thick_washer_thickness", false, FieldKind::Num, ""),
    f("countersunk_head", false, FieldKind::Num, "ISO 10642"),
    f("countersunk_socket", false, FieldKind::Num, ""),
    f("countersunk_socket_depth", false, FieldKind::Num, ""),
    f("countersink", false, FieldKind::Num, "DIN 74 F"),
    f("cap_head", false, FieldKind::Num, "ISO 4762"),
    f("cap_head_height", false, FieldKind::Num, ""),
    f("cap_socket", false, FieldKind::Num, ""),
    f("cap_socket_depth", false, FieldKind::Num, ""),
    f("counterbore", false, FieldKind::Num, "DIN 974-1"),
    f("counterbore_depth", false, FieldKind::Num, ""),
    f("stud_collar", false, FieldKind::Num, "weld stud PD, ISO 13918"),
    f("stud_collar_height", false, FieldKind::Num, ""),
    f("stud_thread_from", false, FieldKind::Num, ""),
    f("stud_pt_flange", false, FieldKind::Num, "weld stud PT"),
    f("stud_pt_flange_height", false, FieldKind::Num, ""),
];
const THREAD_FIELDS: &[FileField] = &[f("diameter", true, FieldKind::Num, "mm, nominal"), f("pitch", true, FieldKind::Num, "mm")];

/// the sizes of bolts, nuts, washers and studs, one row per thread size
pub(crate) const SIZES: Kind = Kind(&FileTable {
    label: "Fastener sizes",
    table: "fasteners",
    file: "fasteners-metric.lua",
    owner: Some("fasteners"),
    builtin: SIZE_TEXT,
    fields: SIZE_FIELDS,
    identity: &|r| cell(r, "size"),
    line: &|r| {
        let n = |k: &str| cell(r, k);
        format!("M{:<5} flats {:>5}  head {:>5}  nut {:>5}  washer {}/{}x{}  hole {}", n("size"), n("across_flats"), n("head_height"), n("nut_height"), n("washer_inside"), n("washer_outside"), n("washer_thickness"), n("hole"))
    },
    head: "   size and the numbers of its parts (mm)",
    ..SIZE_FILE
});

/// the metric threads: nominal diameter and pitch, in the order of the file (the first row that
/// fits is taken)
pub(crate) const THREADS: Kind = Kind(&FileTable {
    label: "Threads",
    table: "threads",
    file: "thread-metric.lua",
    owner: Some("fasteners"),
    builtin: THREAD_TEXT,
    fields: THREAD_FIELDS,
    sorted: false,
    identity: &|r| format!("{} {}", cell(r, "diameter"), cell(r, "pitch")),
    line: &|r| format!("M{:<8} pitch {}", cell(r, "diameter"), cell(r, "pitch")),
    head: "   metric thread: nominal diameter and pitch (mm)",
    ..SIZE_FILE
});

// ---- the executions each norm offers, a file per norm (addons/library.rs `Norma`)

const OFFERS: FileTable = FileTable { owner: Some("fasteners"), ..library::OFFER_FILE };
pub(crate) const OFFER_BOLT: Kind = Kind(&FileTable { label: "Bolts ISO 4017", table: "iso4017", file: "iso-4017.lua", builtin: include_str!("iso-4017.lua"), ..OFFERS });
pub(crate) const OFFER_NUT: Kind = Kind(&FileTable { label: "Nuts ISO 4032", table: "iso4032", file: "iso-4032.lua", builtin: include_str!("iso-4032.lua"), ..OFFERS });
pub(crate) const OFFER_WASHER: Kind = Kind(&FileTable { label: "Washers ISO 7089", table: "iso7089", file: "iso-7089.lua", builtin: include_str!("iso-7089.lua"), ..OFFERS });
pub(crate) const OFFER_THICK: Kind = Kind(&FileTable { label: "Washers DIN 7349", table: "din7349", file: "din-7349.lua", builtin: include_str!("din-7349.lua"), ..OFFERS });
pub(crate) const OFFER_COUNTERSUNK: Kind = Kind(&FileTable { label: "Screws ISO 10642", table: "iso10642", file: "iso-10642.lua", builtin: include_str!("iso-10642.lua"), ..OFFERS });
pub(crate) const OFFER_CAPSCREW: Kind = Kind(&FileTable { label: "Screws ISO 4762", table: "iso4762", file: "iso-4762.lua", builtin: include_str!("iso-4762.lua"), ..OFFERS });
pub(crate) const OFFER_STUD: Kind = Kind(&FileTable { label: "Studs ISO 13918", table: "iso13918", file: "iso-13918.lua", builtin: include_str!("iso-13918.lua"), ..OFFERS });

/// the pitch of a thread size, or why there is none
pub(crate) fn pitch_of(lib: &Library, d: f64) -> Result<f64, String> {
    let same = |r: &&crate::library::SizeRow| (r.n("diameter") - d).abs() < 1e-9;
    match lib.sizes(THREADS).iter().filter(same).min_by_key(|r| r.off) {
        Some(r) if r.off => Err(format!("the thread M{d} is switched off in the settings (settings window, page Threads)")),
        Some(r) => Ok(r.n("pitch")),
        None => Err(format!("M{d} has no row in addons/fasteners/thread-metric.lua")),
    }
}

/// the metric thread of a cylinder (outside) or a hole (inside) of this diameter: nominal
/// diameter and pitch
pub(crate) fn thread_for(lib: &Library, diameter: f64, inside: bool) -> Option<(f64, f64)> {
    let fits = |x: f64| (x - diameter).abs() <= 0.05 + diameter * 0.01;
    let rows: Vec<(f64, f64)> = lib.sizes_on(THREADS).iter().map(|r| (r.n("diameter"), r.n("pitch"))).collect();
    rows.iter().copied().find(|(d, p)| fits(if inside { d - p } else { *d })).or_else(|| rows.iter().copied().find(|(d, _)| fits(*d)))
}

const SIZE_COLUMNS: [Field; 9] = [
    field("size", true, "thread diameter, 8 = M8; needs a row in Threads"),
    field("across_flats", true, "hexagon of bolt and nut"),
    field("head_height", true, "bolt head"),
    field("nut_height", true, "hexagon nut"),
    field("washer_inside", true, "plain washer"),
    field("washer_outside", true, ""),
    field("washer_thickness", true, ""),
    field("hole", true, "the hole a bolt gets"),
    field("preferred", false, "on or off"),
];

/// `table fasteners`: the list of the panel Standard part
static SIZE_LIST: SizeTable = SizeTable {
    name: "fasteners",
    kind: "fastener",
    title: "Fastener sizes",
    page: "Metric",
    owner: "fasteners",
    file: SIZES,
    columns: &["size", "pitch", "hole", "across", "head", "nut"],
    fields: &SIZE_COLUMNS,
    key: &|r| format!("M{}", num_cell(r, "size")),
    cells: &|app, r| {
        let pitch = pitch_of(&app.lib, r.num("size").unwrap_or(0.0)).map(short).unwrap_or_default();
        vec![format!("M{}", num_cell(r, "size")), pitch, num_cell(r, "hole"), num_cell(r, "across_flats"), num_cell(r, "head_height"), num_cell(r, "nut_height")]
    },
    uses: named_size,
    current: &|app| library::current(app, &super::LIBRARY),
};

/// `table threads`
static THREAD_LIST: SizeTable = SizeTable {
    name: "threads",
    kind: "thread",
    title: "Metric threads",
    page: "Metric",
    owner: "fasteners",
    file: THREADS,
    columns: &["thread", "diameter", "pitch"],
    fields: &[field("diameter", true, "nominal, mm"), field("pitch", true, "mm"), field("preferred", false, "on or off")],
    key: &|r| format!("M{}x{}", num_cell(r, "diameter"), num_cell(r, "pitch")),
    cells: &|_, r| vec![format!("M{}x{}", num_cell(r, "diameter"), num_cell(r, "pitch")), num_cell(r, "diameter"), num_cell(r, "pitch")],
    // every thread tag of the part
    uses: |_, d| d.threads().iter().map(|t| format!("M{}x{}", short(t.diameter), short(t.pitch))).collect(),
    current: &|_| None,
};

pub(crate) const TABLES: &[&dyn TableImpl] = &[&SIZE_LIST, &THREAD_LIST];

/// the size of a part whose numbers were typed (no table row is kept with it): a standard part
/// says what it is (`Doc::standard`): "Bolt M8x30", "Nut M8", "Weld stud M8x20"; a washer says
/// "Washer 8.4x16x1.6": its inside is the washer_inside of its size
fn named_size(app: &crate::app::App, d: &crate::doc::Doc) -> Vec<String> {
    let Some(name) = d.standard.as_ref().filter(|_| d.made_from.is_none()) else { return vec![] };
    let lead = |s: &str| s.split('x').next().and_then(|v| v.parse::<f64>().ok());
    let size = match name.strip_prefix("Washer ") {
        Some(rest) => lead(rest).and_then(|i| app.lib.sizes_on(SIZES).iter().find(|r| (r.n("washer_inside") - i).abs() < 1e-3).map(|r| r.n("size"))),
        None => name.split_whitespace().rev().find_map(|w| lead(w.strip_prefix('M')?)),
    };
    size.map(|d| vec![format!("M{}", short(d))]).unwrap_or_default()
}
