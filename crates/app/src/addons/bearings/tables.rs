// the files of sizes of the bearings, one per type and series, and their list windows (the
// commands table bearings60, table bearings62, table bearings63).
use crate::addons::library::{self, SizeTable, SIZE_FILE};
use crate::doc::Doc;
use crate::library_edit::{cell, f, Field as FileField, FieldKind, FileTable, Kind};
use crate::tables::{field, num_cell, Field, TableImpl};

const FILE_FIELDS: &[FileField] = &[
    f("designation", true, FieldKind::Num, "the basic designation, 6204"),
    f("d", true, FieldKind::Num, "mm, the bore"),
    f("outside", true, FieldKind::Num, "mm, the outside diameter D"),
    f("width", true, FieldKind::Num, "mm, the width B"),
    f("corner_radius", true, FieldKind::Num, "mm, r_s min"),
];

/// a deep groove series
const DEEP: FileTable = FileTable {
    owner: Some("bearings"),
    fields: FILE_FIELDS,
    identity: &|r| cell(r, "designation"),
    line: &|r| {
        let n = |k: &str| cell(r, k);
        format!("{:<6} d {:>4}  D {:>4}  B {:>4}  r {:>4}", n("designation"), n("d"), n("outside"), n("width"), n("corner_radius"))
    },
    head: "   deep groove ball bearing: bore, outside, width, corner (mm)",
    ..SIZE_FILE
};

pub(crate) const DEEP_60: Kind = Kind(&FileTable { label: "Bearings 60", table: "bearings60", file: "deep-groove-60.lua", builtin: include_str!("deep-groove-60.lua"), ..DEEP });
pub(crate) const DEEP_62: Kind = Kind(&FileTable { label: "Bearings 62", table: "bearings62", file: "deep-groove-62.lua", builtin: include_str!("deep-groove-62.lua"), ..DEEP });
pub(crate) const DEEP_63: Kind = Kind(&FileTable { label: "Bearings 63", table: "bearings63", file: "deep-groove-63.lua", builtin: include_str!("deep-groove-63.lua"), ..DEEP });

/// the materials a bearing is offered in (addons/library.rs `Norma`)
pub(crate) const OFFERS: Kind = Kind(&FileTable { label: "Bearings DIN 625", table: "din625", file: "din-625.lua", owner: Some("bearings"), builtin: include_str!("din-625.lua"), ..library::OFFER_FILE });

const COLUMNS: [Field; 6] = [
    field("designation", true, "the basic designation, 6204"),
    field("d", true, "mm, the bore"),
    field("outside", true, "mm, the outside diameter D"),
    field("width", true, "mm, the width B"),
    field("corner_radius", true, "mm, r_s min"),
    field("preferred", false, "on or off"),
];

const LIST: SizeTable = SizeTable {
    name: "",
    kind: "",
    title: "",
    page: "Sizes",
    owner: "bearings",
    file: DEEP_60,
    columns: &["size", "d", "D", "B", "r"],
    fields: &COLUMNS,
    key: &|r| num_cell(r, "designation"),
    cells: &|_, r| ["designation", "d", "outside", "width", "corner_radius"].iter().map(|k| num_cell(r, k)).collect(),
    uses: named_size,
    current: &|app| library::current(app, &super::LIBRARY),
};

static LIST_60: SizeTable = SizeTable { name: "bearings60", kind: "bearings60", title: "Ball bearings, series 60", file: DEEP_60, ..LIST };
static LIST_62: SizeTable = SizeTable { name: "bearings62", kind: "bearings62", title: "Ball bearings, series 62", file: DEEP_62, ..LIST };
static LIST_63: SizeTable = SizeTable { name: "bearings63", kind: "bearings63", title: "Ball bearings, series 63", file: DEEP_63, ..LIST };

pub(crate) const TABLES: &[&dyn TableImpl] = &[&LIST_60, &LIST_62, &LIST_63];

/// the size of a bearing whose numbers were typed: it says what it is, "Ball bearing 6204-2Z"
fn named_size(_: &crate::app::App, d: &Doc) -> Vec<String> {
    let mine = d.standard.as_ref().filter(|_| d.library == Some("bearings") && d.made_from.is_none());
    mine.and_then(|s| s.strip_prefix(super::parts::NAME)).map(|s| vec![s.trim().split('-').next().unwrap_or("").to_string()]).unwrap_or_default()
}
