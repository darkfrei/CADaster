// CADaster as an MCP server (Model Context Protocol): a language model drives the program
// with the same text commands the mouse sends.
//
//   cadaster --mcp      speaks MCP on stdin/stdout (JSON-RPC, one message per line). This is
//                       what an MCP client starts.
// When a CADaster window is open, it listens on 127.0.0.1 (settings: mcp.port) and the
// --mcp process hands every tool call to it: the model works in the window the person
// sees. Without a window the --mcp process works alone on project.cadaster.
//
// Few tools on purpose (see docs/research-mcp-llm-cad.md): one for commands, one for help,
// state, measuring, a picture, undo, saving STEP.
use crate::app::App;
use std::io::{BufRead, Write};

// ---- a small JSON reader (requests are small and trusted to be JSON) ----

#[derive(Clone, Debug, PartialEq)]
pub enum J {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<J>),
    Obj(Vec<(String, J)>),
}

impl J {
    pub fn get(&self, key: &str) -> Option<&J> {
        match self {
            J::Obj(o) => o.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn text(&self, key: &str) -> Option<&str> {
        match self.get(key) {
            Some(J::Str(s)) => Some(s),
            _ => None,
        }
    }

    pub fn num(&self, key: &str) -> Option<f64> {
        match self.get(key) {
            Some(J::Num(n)) => Some(*n),
            _ => None,
        }
    }

    /// back to JSON text
    pub fn print(&self) -> String {
        match self {
            J::Null => String::from("null"),
            J::Bool(b) => b.to_string(),
            J::Num(n) if n.fract() == 0.0 && n.abs() < 1e15 => format!("{}", *n as i64),
            J::Num(n) => format!("{n}"),
            J::Str(s) => quote(s),
            J::Arr(a) => format!("[{}]", a.iter().map(J::print).collect::<Vec<_>>().join(",")),
            J::Obj(o) => format!("{{{}}}", o.iter().map(|(k, v)| format!("{}:{}", quote(k), v.print())).collect::<Vec<_>>().join(",")),
        }
    }
}

pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

struct P<'a> {
    c: &'a [u8],
    at: usize,
}

impl P<'_> {
    fn space(&mut self) {
        while self.c.get(self.at).is_some_and(|c| c.is_ascii_whitespace()) {
            self.at += 1;
        }
    }

    fn value(&mut self) -> Result<J, String> {
        self.space();
        match self.c.get(self.at).copied() {
            None => Err(String::from("JSON ends early")),
            Some(b'{') => {
                self.at += 1;
                let mut o = vec![];
                loop {
                    self.space();
                    match self.c.get(self.at) {
                        Some(b'}') => {
                            self.at += 1;
                            return Ok(J::Obj(o));
                        }
                        Some(b',') => self.at += 1,
                        _ => {
                            let J::Str(k) = self.value()? else { return Err(String::from("JSON: a name must be a text")) };
                            self.space();
                            if self.c.get(self.at) != Some(&b':') {
                                return Err(String::from("JSON: a colon is missing"));
                            }
                            self.at += 1;
                            o.push((k, self.value()?));
                        }
                    }
                }
            }
            Some(b'[') => {
                self.at += 1;
                let mut a = vec![];
                loop {
                    self.space();
                    match self.c.get(self.at) {
                        Some(b']') => {
                            self.at += 1;
                            return Ok(J::Arr(a));
                        }
                        Some(b',') => self.at += 1,
                        _ => a.push(self.value()?),
                    }
                }
            }
            Some(b'"') => {
                self.at += 1;
                let mut s: Vec<u8> = vec![];
                loop {
                    match self.c.get(self.at).copied() {
                        None => return Err(String::from("JSON: a text is not closed")),
                        Some(b'"') => {
                            self.at += 1;
                            return String::from_utf8(s).map(J::Str).map_err(|_| String::from("JSON: bad text"));
                        }
                        Some(b'\\') => {
                            let e = self.c.get(self.at + 1).copied().unwrap_or(b'\\');
                            self.at += 2;
                            match e {
                                b'n' => s.push(b'\n'),
                                b't' => s.push(b'\t'),
                                b'r' => s.push(b'\r'),
                                b'b' => s.push(8),
                                b'f' => s.push(12),
                                b'u' => {
                                    let hex = std::str::from_utf8(self.c.get(self.at..self.at + 4).unwrap_or(b"0020")).unwrap_or("0020");
                                    let mut code = u32::from_str_radix(hex, 16).unwrap_or(0x20);
                                    self.at += 4;
                                    // two halves of one sign
                                    if (0xd800..0xdc00).contains(&code) && self.c.get(self.at..self.at + 2) == Some(b"\\u") {
                                        let low = std::str::from_utf8(self.c.get(self.at + 2..self.at + 6).unwrap_or(b"dc00")).ok().and_then(|h| u32::from_str_radix(h, 16).ok()).unwrap_or(0xdc00);
                                        code = 0x10000 + ((code - 0xd800) << 10) + (low.saturating_sub(0xdc00));
                                        self.at += 6;
                                    }
                                    let mut buf = [0u8; 4];
                                    s.extend_from_slice(char::from_u32(code).unwrap_or(' ').encode_utf8(&mut buf).as_bytes());
                                }
                                other => s.push(other),
                            }
                        }
                        Some(c) => {
                            s.push(c);
                            self.at += 1;
                        }
                    }
                }
            }
            Some(_) => {
                let from = self.at;
                while self.c.get(self.at).is_some_and(|c| !matches!(c, b',' | b'}' | b']') && !c.is_ascii_whitespace()) {
                    self.at += 1;
                }
                match std::str::from_utf8(&self.c[from..self.at]).unwrap_or("") {
                    "null" => Ok(J::Null),
                    "true" => Ok(J::Bool(true)),
                    "false" => Ok(J::Bool(false)),
                    n => n.parse::<f64>().map(J::Num).map_err(|_| format!("JSON: not a value: {n}")),
                }
            }
        }
    }
}

pub fn parse(text: &str) -> Result<J, String> {
    P { c: text.as_bytes(), at: 0 }.value()
}

// ---- a picture as PNG, packed with a small deflate of its own, and base64 ----

// bits go out lowest first; Huffman codes are written highest bit first
struct Bits {
    out: Vec<u8>,
    hold: u32,
    count: u32,
}

impl Bits {
    fn put(&mut self, value: u32, bits: u32) {
        self.hold |= value << self.count;
        self.count += bits;
        while self.count >= 8 {
            self.out.push(self.hold as u8);
            self.hold >>= 8;
            self.count -= 8;
        }
    }

    fn code(&mut self, code: u32, bits: u32) {
        let mut turned = 0;
        for i in 0..bits {
            turned |= ((code >> i) & 1) << (bits - 1 - i);
        }
        self.put(turned, bits);
    }

    // a literal byte or a length sign in the fixed code of deflate
    fn sign(&mut self, s: u32) {
        match s {
            0..=143 => self.code(0x30 + s, 8),
            144..=255 => self.code(0x190 + s - 144, 9),
            256..=279 => self.code(s - 256, 7),
            _ => self.code(0xc0 + s - 280, 8),
        }
    }
}

const LEN_BASE: [u32; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_MORE: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const FAR_BASE: [u32; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const FAR_MORE: [u32; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

// deflate with the fixed code: every piece is a byte or "the same as `far` bytes back, for
// `len` bytes". Pictures of a program are mostly runs, so the simple search is enough.
fn deflate(data: &[u8]) -> Vec<u8> {
    let mut b = Bits { out: vec![0x78, 0x01], hold: 0, count: 0 };
    b.put(1, 1);
    b.put(1, 2);
    let mut last = vec![usize::MAX; 1 << 15];
    let key = |i: usize| ((data[i] as usize) << 7 ^ (data[i + 1] as usize) << 4 ^ data[i + 2] as usize) & 0x7fff;
    let mut i = 0;
    while i < data.len() {
        let (mut len, mut far) = (0, 0);
        if i + 3 <= data.len() {
            let k = key(i);
            let at = last[k];
            last[k] = i;
            // the place this start was seen last, and the byte before (a run of one value)
            for from in [at, i.wrapping_sub(1)] {
                if from < i && i - from <= 32768 {
                    let mut n = 0;
                    while n < 258 && i + n < data.len() && data[from + n] == data[i + n] {
                        n += 1;
                    }
                    if n > len {
                        (len, far) = (n, i - from);
                    }
                }
            }
        }
        if len >= 3 {
            let lc = (0..29).rev().find(|c| LEN_BASE[*c] <= len as u32).unwrap_or(0);
            b.sign(257 + lc as u32);
            b.put(len as u32 - LEN_BASE[lc], LEN_MORE[lc]);
            let fc = (0..30).rev().find(|c| FAR_BASE[*c] <= far as u32).unwrap_or(0);
            b.code(fc as u32, 5);
            b.put(far as u32 - FAR_BASE[fc], FAR_MORE[fc]);
            i += len;
        } else {
            b.sign(data[i] as u32);
            i += 1;
        }
    }
    b.sign(256);
    if b.count > 0 {
        b.put(0, 8 - b.count);
    }
    let (mut x, mut y) = (1u32, 0u32);
    for v in data {
        x = (x + *v as u32) % 65521;
        y = (y + x) % 65521;
    }
    b.out.extend_from_slice(&((y << 16) | x).to_be_bytes());
    b.out
}

fn png(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
    fn crc(data: &[u8]) -> u32 {
        let mut c = 0xffff_ffffu32;
        for b in data {
            c ^= *b as u32;
            for _ in 0..8 {
                c = if c & 1 == 1 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
            }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc(&body).to_be_bytes());
    }
    // every row as the difference to the row above (filter 2): equal rows become zeros
    let stride = w * 3;
    let mut raw = Vec::with_capacity((stride + 1) * h);
    for y in 0..h {
        raw.push(2);
        for x in 0..stride {
            let above = if y > 0 { rgb[(y - 1) * stride + x] } else { 0 };
            raw.push(rgb[y * stride + x].wrapping_sub(above));
        }
    }
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut head = vec![];
    head.extend_from_slice(&(w as u32).to_be_bytes());
    head.extend_from_slice(&(h as u32).to_be_bytes());
    head.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &head);
    chunk(&mut out, b"IDAT", &deflate(&raw));
    chunk(&mut out, b"IEND", &[]);
    out
}

fn base64(data: &[u8]) -> String {
    const ABC: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        out.push(ABC[(n >> 18) as usize & 63] as char);
        out.push(ABC[(n >> 12) as usize & 63] as char);
        out.push(if c.len() > 1 { ABC[(n >> 6) as usize & 63] as char } else { '=' });
        out.push(if c.len() > 2 { ABC[n as usize & 63] as char } else { '=' });
    }
    out
}

// ---- the tools ----

/// what a tool answers: a text, maybe a picture (PNG as base64), and whether it failed
pub struct Reply {
    pub text: String,
    pub picture: Option<String>,
    pub failed: bool,
}

impl Reply {
    fn ok(text: String) -> Reply {
        Reply { text, picture: None, failed: false }
    }

    fn no(text: String) -> Reply {
        Reply { text, picture: None, failed: true }
    }

    pub fn line(&self) -> String {
        format!("{{\"text\":{},\"failed\":{},\"picture\":{}}}", quote(&self.text), self.failed, self.picture.as_ref().map_or(String::from("null"), |p| quote(p)))
    }

    fn from_line(line: &str) -> Option<Reply> {
        let j = parse(line).ok()?;
        Some(Reply { text: j.text("text")?.to_string(), picture: j.text("picture").map(str::to_string), failed: j.get("failed") == Some(&J::Bool(true)) })
    }
}

pub const TOOLS: &str = r#"[
{"name":"cad_command","description":"Run CADaster commands, one per line, in order. Each line is one text command (the same the mouse sends). Stops at the first command that fails and says which and why; the commands before it stay done. Answers one line per command: the command, then what the program said (new names, volume in mm3, number of faces). Units: mm and degrees. Use cad_help for the commands.","inputSchema":{"type":"object","properties":{"commands":{"type":"string","description":"One command per line, for example: part Plate\nrect 0 0 60 40\nextrude 10"}},"required":["commands"]}},
{"name":"cad_help","description":"The commands of CADaster with one example each. Without a topic: the list of topics and the basic way of working. With a topic (sketch, extrude, tree, place, sheet, direct, standard, marks, thread, files): the commands of that topic.","inputSchema":{"type":"object","properties":{"topic":{"type":"string"}}}},
{"name":"cad_state","description":"The project as text: every row of the tree with its name and kind, for parts the volume, the number of faces and their sketches; which part is active and which sketch is open.","inputSchema":{"type":"object","properties":{}}},
{"name":"cad_measure","description":"Exact numbers of parts from the geometry kernel: volume (mm3), number of faces, and the box the part fills in space (min and max corner, mm). Without a name: all parts.","inputSchema":{"type":"object","properties":{"part":{"type":"string","description":"The name of a part; leave out for all parts"}}}},
{"name":"cad_view","description":"A picture of the model as the program draws it (PNG). view: corner (from the front, right and above), front (straight at the plane of the open sketch) or current. Costs many tokens: use cad_state and cad_measure for checking numbers, the picture for checking shape.","inputSchema":{"type":"object","properties":{"view":{"type":"string","enum":["corner","front","current"]},"fit":{"type":"boolean","description":"show the whole active part (default true)"}}}},
{"name":"cad_undo","description":"Takes back the last command of the project (any kind: a sketch line, an extrude, a new part, a delete). Can be called several times.","inputSchema":{"type":"object","properties":{"times":{"type":"number"}}}},
{"name":"cad_save_step","description":"Writes a STEP file. With part: that part alone, in its own coordinates. Without: the whole project as one assembly file with every part at its place.","inputSchema":{"type":"object","properties":{"path":{"type":"string","description":"Where to write, a full path ending in .step"},"part":{"type":"string"}},"required":["path"]}},
{"name":"cad_save_stl","description":"Writes a binary STL file for 3D printing. With part: that part alone, in its own coordinates. Without: the whole project, every part at its place. Threaded standard parts (bolt, nut, countersunk, capscrew) are written with their real thread (thread angle per part: command threadform).","inputSchema":{"type":"object","properties":{"path":{"type":"string","description":"Where to write, a full path ending in .stl"},"part":{"type":"string"}},"required":["path"]}}
]"#;

pub const HELP: &str = "\
# basics
A project is a tree of rows: assemblies, parts, planes. Every row has a NAME that is used once; in commands a name with spaces goes in double quotes.
One part is ACTIVE: sketch and body commands go to it. A part is made of sketches in order: the first makes the body, later ones lie on a flat face and add to or cut from it.
One sketch of the active part is OPEN: drawing commands go into it. Units: mm, degrees. Sketch coordinates are x y in the plane of the sketch.
Typical: part Plate / rect 0 0 60 40 / circle 30 20 5 / extrude 10 / sketch cut on 1 top / circle 10 10 3 / extrude 4 cut
Check with cad_state and cad_measure. A command that fails changes nothing and says why.
Topics for cad_help: sketch, extrude, tree, place, sheet, direct, standard, marks, thread, files.

# sketch
rect x1 y1 x2 y2                      a rectangle (closed outline) by two opposite corners
poly x1 y1 x2 y2 x3 y3 ...            a closed outline through these points
ngon cx cy sides across_flats turn    a regular polygon: ngon 0 0 6 30 30 is a hexagon 30 across flats
circle cx cy radius                   a circle (radius, not diameter)
chain x1 y1 x2 y2 ...                 an OPEN chain of lines: the profile of a bent sheet
An outline inside a larger one becomes a hole when extruded.
len <line> <mm>   dia <circle> <mm>   set the length of a line or the diameter of a circle (numbers from 0, in drawing order)
moveline <line> dx dy   movecircle <circle> dx dy   move an outline or a circle
aux x y dx dy                         a helper line through a point in a direction (not part of the body)
clear                                 empty the open sketch
edit <n>                              open sketch n of the active part (from 1): later commands change it, the body follows
sketch add on <n> top                 a new sketch on the top of what sketch n made; it will add material
sketch cut on <n> top|floor|bottom    a new sketch that will cut: top (end of an added pull), floor (bottom of a cut), bottom (under the first body)
A sketch made with \"on\" follows that sketch when its height changes; its origin and axes are those of sketch n.

# extrude
extrude <mm>                          pull the open sketch straight; for the first sketch of a part a height below 0 goes to the other side
extrude <mm> add|cut                  for a sketch on a face: add material or cut that deep
extrude <mm> [add|cut] angle <deg>    with a draft angle: the walls lean inward
extrude <mm> twist <deg>              first sketch only: the outline turns evenly by that angle while it is pulled (a helical gear); below 0 turns the other way
helix <pitch mm> <turns>              first sketch only: the closed outline of lines, to the right of the vertical line x = 0, goes round that line and climbs the pitch per turn (a thread ridge, a spring); pitch below 0: left hand; the outline must be lower than the pitch
revolve                               first sketch only: the closed outline of lines is turned a full turn around the vertical line x = 0 of the sketch
chamfer <deg>                         sketch on a face with ONE circle: everything outside the cone through that circle is cut away (30 for bolt heads and nuts)

# tree
part [name]                           a new part (it becomes active, its first sketch is open) on the current plane
assembly [name]                       a new assembly; new parts go into it
plane ox oy oz ux uy uz vx vy vz nx ny nz [name]   a new plane: origin, x axis, y axis, normal; new parts are sketched on it
pick <row>                            make a part active, or choose the assembly or plane for new parts; pick root: new parts go to the top level
rename <row> <new name>               delete <row>      hide <row>      show <row>
move <row> <assembly>|root            put a row into an assembly or to the top level
copy <row>                            a part of its own with the same sketches
instance <row>                        the same part once more (it follows every change of the part)
list                                  the tree as text

# place
place dx dy dz <row> [row ...]        move rows by a step in space
turn x|y|z <deg> cx cy cz <row> [row ...]   turn rows around an axis of space through the point cx cy cz
A new copy or instance lies exactly on the original until it is placed.

# sheet
sheet <thickness> <inside_radius> <k> [length <mm>] [flip]
  first sketch only. A closed outline becomes a flat sheet of the thickness. An open chain becomes the profile of a bent sheet pulled to the length: every corner is a bend with the inside radius; the drawn lines are one surface, the material lies on their left (flip: right). k: where the fibre that keeps its length lies, from the inside, as part of the thickness (0.33 is usual for radius = thickness).
flat <row>                            the flat pattern of a bent sheet as a new part beside it

tray <width> <depth> <t> <r> <k> <angle> <length> [<angle> <length> ...]   a box folded from one sheet: the floor rectangle, then the same bends on all four sides: up by the angle (90 = upright, less = leaning outward), a straight piece of that length; further pairs bend the rim back outward. The walls meet at the corners. Example: tray 200 120 4 10 0.4 90 50. First body of a part only. flat \"<tray>\" [gap <mm>] makes its flat blank as a new part: gap is the distance between neighbouring walls at the corners when folded

# direct
Rows are named name.n1.n2: the name and the numbers are kept apart, the program gives the numbers (Part.1, Part.2; a copy of Part.2 is Part.2.1); use the label in quotes: \"Part.2\". Sketches stand first in the tree; a sketch never becomes a body: extrude, revolve, sheet on it make new parts.
newsketch [name]                      a sketch of its own (a row [S]) on the current plane; draw into it with the sketch commands
make <mm> [angle <deg>] [\"<sketch>\" ...]   DIRECT modeling: every separate outline of the active sketch (or of the sketches named) becomes a new part of its own, pulled to the height (below 0: the other side); holes inside an outline stay holes. The sketch stays and is free of the parts
cut \"<part>\" by \"<tool>\"          the tool part is cut out of the part where it stands; fuse \"<part>\" with \"<tool>\" joins it on; common \"<part>\" with \"<tool>\" keeps what both hold. The tool is hidden and stays a part: move it and the part follows. combine \"<part>\" off takes all of it back. Bodies with flat faces only for now
material <name> | material off        the material of the active part (a name of library/materials.lua): color and mass
color #rrggbb | color off             a color of its own for the active part (wins over the material)
eye <sketch number> on|off            show or hide a sketch of the active part among the bodies

# standard
bolt M8 30 [name]                     a hexagon bolt from library/fasteners-metric.lua: thread size and length. Its origin lies under the head, the shank runs along +Z. Place it with: place dx dy dz \"Bolt M8x30\"
nut M8 [name]                         a hexagon nut; its origin lies in the middle of its lower face
washer M8 [name]                      a plain washer, lying on z = 0
A bolt carries a hidden NEGATIVE BODY: a cylinder as wide as the clearance hole and as long as the shank. Wherever the bolt stands, that hole is cut out of every other part it reaches (not out of standard parts); move the bolt and the hole moves. list shows \"cut by negative bodies\" or why a hole could not be cut. The bolt may stand in any direction, but each time its hole goes into or out of the material it must lie inside one flat face, clear of edges, round faces and other holes; a hole that cannot be cut is left out.
countersunk M6 20 [name]              a countersunk screw with a hexagon socket: the top of its head is z = 0; it cuts its hole and its countersink
capscrew M6 16 [name]                 a socket head cap screw: origin under the head; its negative body has a counterbore, cut where the head is sunk into material
washer M8 thick                       a thick washer (DIN 7349)
stud M12 30 [name]                    a weld stud: its weld face is z = 0, it stands along +Z; no hole
hole <diameter> <from> <to> [cone <diameter> <angle> | step <diameter> <depth>]   gives the ACTIVE part a negative body of its own: a hole around its axis (the normal of its first sketch through its origin), from..to mm along it, with a countersink or a counterbore at its start; hole off removes it
threadform <angle>                    the active threaded standard part is printed (STL) with this angle between the flanks: 60 metric, 90 prints without supports
detail holes on|off, detail sinks on|off, detail chamfer <mm>   switches of the program (not steps of the project): whether negative bodies cut holes, whether with countersinks and counterbores, and a chamfer on the hole edges
standard <text> | standard off        marks the active part as a standard part (it is then not cut by negative bodies)

# marks
mark <x> <y> <name>                   a named point in the open sketch (mark <name> off removes it). Marks say where bolts go
fix \"<row>\" on \"<part>\" <mark> [flip]   the row (a bolt) is put with its origin on the mark and its Z along the normal of that sketch (flip: the other way); it follows the part from then on. fix \"<row>\" off frees it
join \"<part>\" <mark> to \"<other>\" <mark>   the part is moved (not turned) so that its mark lies on the axis through the mark of the other part, and follows that part; along the axis it keeps its place. A second join of the same part is only checked. join \"<part>\" off
Typical: a mark 15 mm from the left edge in the sketch of one plate, a mark 15 mm from the right edge in the other, join them, fix the bolt on one mark: move either plate and the bolt and both holes stay right.

# thread
thread <circle> <diameter> <pitch> [length]   a thread TAG on the cylinder or hole made by a circle of the open sketch (thread 0 20 2.5 is M20). The body stays smooth; the tag is a note that is shown and listed.
thread <circle> off                   removes the tag

# files
The project is kept in project.cadaster in the folder work beside the program after every command (the list of commands that made it).
cad_save_step writes STEP files, cad_save_stl STL files (threaded standard parts with their real thread). undo takes back the last command.
";

fn help(topic: &str) -> String {
    let topic = topic.trim().to_lowercase();
    let wanted = if topic.is_empty() { String::from("basics") } else { topic };
    let mut out = String::new();
    let mut on = false;
    for line in HELP.lines() {
        if let Some(name) = line.strip_prefix("# ") {
            on = name == wanted;
            continue;
        }
        if on {
            out.push_str(line);
            out.push('\n');
        }
    }
    if out.is_empty() {
        return format!("no such topic: {wanted}. Topics: basics, sketch, extrude, tree, place, sheet, direct, standard, marks, thread, files");
    }
    out
}

fn state(app: &App) -> String {
    let d = app.doc();
    let (sketches, open) = d.sketches();
    format!("{}\nactive part: \"{}\"; open sketch: {} of {} ({})", app.project.list(), d.name, open + 1, sketches.len(), sketches[open])
}

fn measure(app: &App, only: Option<&str>) -> Reply {
    let mut out = vec![];
    for (i, n) in app.project.nodes.iter().enumerate() {
        if only.is_some_and(|o| o != n.name) {
            continue;
        }
        let Some(p) = app.part_of(i) else { continue };
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for q in &p.points {
            for k in 0..3 {
                lo[k] = lo[k].min(q[k]);
                hi[k] = hi[k].max(q[k]);
            }
        }
        out.push(format!(
            "\"{}\": volume {:.3} mm3, {} faces, box from {:.3} {:.3} {:.3} to {:.3} {:.3} {:.3} (size {:.3} x {:.3} x {:.3})",
            n.name, p.volume, p.faces, lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]
        ));
    }
    match (out.is_empty(), only) {
        (true, Some(o)) => Reply::no(format!("there is no part with a body named {o}. cad_state lists the names")),
        (true, None) => Reply::ok(String::from("no part has a body yet")),
        _ => Reply::ok(out.join("\n")),
    }
}

/// runs one tool on the program
pub fn call(app: &mut App, name: &str, args: &J) -> Reply {
    match name {
        "cad_command" => {
            let Some(text) = args.text("commands") else { return Reply::no(String::from("cad_command needs commands: a text with one command per line")) };
            let mut out = vec![];
            for cmd in text.lines().flat_map(|l| l.split(';')).map(str::trim).filter(|c| !c.is_empty() && !c.starts_with('#')) {
                let ok = app.run(cmd);
                out.push(format!("{cmd} -> {}", app.note.trim_start_matches("! ")));
                if !ok {
                    out.push(String::from("STOPPED here: this command failed and changed nothing; the commands before it are done. cad_help explains the commands."));
                    return Reply::no(out.join("\n"));
                }
            }
            match out.is_empty() {
                true => Reply::no(String::from("no command given")),
                false => Reply::ok(out.join("\n")),
            }
        }
        "cad_help" => Reply::ok(help(args.text("topic").unwrap_or(""))),
        "cad_state" => Reply::ok(state(app)),
        "cad_measure" => measure(app, args.text("part")),
        "cad_undo" => {
            let times = args.num("times").unwrap_or(1.0).clamp(1.0, 100.0) as usize;
            let mut out = vec![];
            for _ in 0..times {
                let ok = app.run("undo");
                out.push(app.note.clone());
                if !ok {
                    return Reply::no(out.join("\n"));
                }
            }
            Reply::ok(out.join("\n"))
        }
        "cad_view" => {
            match args.text("view").unwrap_or("current") {
                "corner" => app.key('h'),
                "front" => app.key('f'),
                _ => {}
            }
            if args.get("fit") != Some(&J::Bool(false)) {
                app.key('x');
            }
            // a picture of a fixed, moderate size, whatever the window is
            let size = app.size;
            app.size = (960, 640);
            if args.get("fit") != Some(&J::Bool(false)) {
                app.key('x');
            }
            let c = app.frame();
            app.size = size;
            let mut px = vec![0u32; c.w * c.h];
            crate::soft::paint(&c, &mut px);
            let rgb: Vec<u8> = px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
            Reply { text: format!("picture {} x {} pixels; {}", c.w, c.h, state(app)), picture: Some(base64(&png(c.w, c.h, &rgb))), failed: false }
        }
        "cad_save_step" => {
            let Some(path) = args.text("path") else { return Reply::no(String::from("cad_save_step needs path")) };
            let text = match args.text("part") {
                Some(name) => match app.project.nodes.iter().position(|n| n.name == name).and_then(|i| app.part_of(i)) {
                    Some(p) => Ok(p.step().to_string()),
                    None => Err(format!("there is no part with a body named {name}")),
                },
                None => crate::stepasm::write(&app.project, None, "Project", &app.export_turn()),
            };
            match text.and_then(|t| std::fs::write(path, t).map_err(|e| e.to_string())) {
                Ok(()) => Reply::ok(format!("written: {path}")),
                Err(e) => Reply::no(e),
            }
        }
        "cad_save_stl" => {
            let Some(path) = args.text("path") else { return Reply::no(String::from("cad_save_stl needs path")) };
            let node = match args.text("part") {
                Some(name) => match app.project.nodes.iter().position(|n| n.name == name) {
                    Some(i) => Some(i),
                    None => return Reply::no(format!("there is no row named {name}")),
                },
                None => None,
            };
            match app.save_stl(node, Some(path)) {
                true => Reply::ok(app.note.clone()),
                false => Reply::no(app.note.clone()),
            }
        }
        other => Reply::no(format!("there is no tool {other}")),
    }
}

// ---- the window listens, the --mcp process speaks MCP ----

/// a tool call that came in from an --mcp process, and where its answer goes
pub type Asked = (String, std::sync::mpsc::Sender<String>);

/// the window side: takes tool calls on 127.0.0.1:port, one JSON line each, and hands them
/// to the window (wake tells it to look)
pub fn listen(port: u16, to_window: std::sync::mpsc::Sender<Asked>, wake: impl Fn() + Send + 'static) -> Result<(), String> {
    let server = std::net::TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("mcp: port {port} is taken ({e})"))?;
    std::thread::spawn(move || {
        for mut stream in server.incoming().flatten() {
            let mut reader = std::io::BufReader::new(match stream.try_clone() {
                Ok(s) => s,
                Err(_) => continue,
            });
            let mut line = String::new();
            while reader.read_line(&mut line).is_ok_and(|n| n > 0) {
                let (answer, here) = std::sync::mpsc::channel();
                if to_window.send((line.trim().to_string(), answer)).is_err() {
                    return;
                }
                wake();
                let Ok(reply) = here.recv() else { return };
                if stream.write_all(format!("{reply}\n").as_bytes()).is_err() {
                    break;
                }
                line.clear();
            }
        }
    });
    Ok(())
}

/// the window answers one tool call line
pub fn answer(app: &mut App, line: &str) -> String {
    match parse(line) {
        Ok(j) => call(app, j.text("name").unwrap_or(""), j.get("arguments").unwrap_or(&J::Null)).line(),
        Err(e) => Reply::no(e).line(),
    }
}

// asks an open window; None: there is none
fn ask_window(port: u16, name: &str, args: &J) -> Option<Reply> {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let mut stream = std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_millis(300)).ok()?;
    stream.write_all(format!("{{\"name\":{},\"arguments\":{}}}\n", quote(name), args.print()).as_bytes()).ok()?;
    let mut text = String::new();
    let mut reader = std::io::BufReader::new(stream);
    reader.read_line(&mut text).ok()?;
    Reply::from_line(&text)
}

/// speaks MCP on stdin and stdout until stdin ends
pub fn serve(app: &mut App, port: u16) {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines().map_while(Result::ok) {
        let Ok(msg) = parse(&line) else { continue };
        let Some(id) = msg.get("id").map(J::print) else { continue };
        let result = match msg.text("method").unwrap_or("") {
            "initialize" => {
                let version = msg.get("params").and_then(|p| p.text("protocolVersion")).unwrap_or("2025-06-18");
                Ok(format!(
                    "{{\"protocolVersion\":{},\"capabilities\":{{\"tools\":{{}}}},\"serverInfo\":{{\"name\":\"cadaster\",\"version\":{}}},\"instructions\":{}}}",
                    quote(version),
                    quote(env!("CARGO_PKG_VERSION")),
                    quote("CADaster is a mechanical CAD. Call cad_help first: it explains the few text commands. Work in small steps with cad_command, check with cad_state and cad_measure, look with cad_view only when the shape matters.")
                ))
            }
            "ping" => Ok(String::from("{}")),
            "tools/list" => Ok(format!("{{\"tools\":{}}}", TOOLS.replace('\n', ""))),
            "tools/call" => {
                let params = msg.get("params").cloned().unwrap_or(J::Null);
                let (name, args) = (params.text("name").unwrap_or("").to_string(), params.get("arguments").cloned().unwrap_or(J::Obj(vec![])));
                // the open window does the work when there is one
                let reply = ask_window(port, &name, &args).unwrap_or_else(|| call(app, &name, &args));
                let mut content = vec![format!("{{\"type\":\"text\",\"text\":{}}}", quote(&reply.text))];
                if let Some(p) = &reply.picture {
                    content.push(format!("{{\"type\":\"image\",\"data\":{},\"mimeType\":\"image/png\"}}", quote(p)));
                }
                Ok(format!("{{\"content\":[{}],\"isError\":{}}}", content.join(","), reply.failed))
            }
            other => Err(format!("{{\"code\":-32601,\"message\":{}}}", quote(&format!("method not found: {other}")))),
        };
        let text = match result {
            Ok(r) => format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"result\":{r}}}"),
            Err(e) => format!("{{\"jsonrpc\":\"2.0\",\"id\":{id},\"error\":{e}}}"),
        };
        if writeln!(out, "{text}").and_then(|_| out.flush()).is_err() {
            return;
        }
    }
}
