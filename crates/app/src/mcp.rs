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
// state, measuring, a picture, undo, saving STEP. Those for the window itself (its picture, a show, a key, its
// log) and the answers in every state of the window: mcp_window.rs.
use crate::app::App;
use crate::mcp_window::Asked;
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

pub(crate) fn png(w: usize, h: usize, rgb: &[u8]) -> Vec<u8> {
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

// the bytes that `deflate` made: one block with the fixed code. None: it is something else, or damaged
fn inflate(data: &[u8], most: usize) -> Option<Vec<u8>> {
    let mut at = 16;
    let mut bit = || {
        let b = *data.get(at / 8)? as u32 >> (at % 8) & 1;
        at += 1;
        Some(b)
    };
    if data.get(..2)? != [0x78, 0x01] || (bit()?, bit()?, bit()?) != (1, 1, 0) {
        return None;
    }
    let mut out: Vec<u8> = vec![];
    loop {
        // the fixed code: 7 bits for 256..=279, 8 for 0..=143 and 280..=287, 9 for 144..=255
        let mut code = 0;
        for _ in 0..7 {
            code = code << 1 | bit()?;
        }
        let sign = if code <= 0x17 {
            code + 256
        } else {
            code = code << 1 | bit()?;
            match code {
                0x30..=0xbf => code - 0x30,
                0xc0..=0xc7 => code - 0xc0 + 280,
                _ => (code << 1 | bit()?).checked_sub(0x190)? + 144,
            }
        };
        let mut more = |n: u32| (0..n).try_fold(0u32, |v, i| Some(v | bit()? << i));
        match sign {
            0..=255 => out.push(sign as u8),
            256 => return Some(out),
            _ => {
                let k = sign as usize - 257;
                let len = LEN_BASE.get(k)? + more(LEN_MORE[k])?;
                let f = (0..5).try_fold(0usize, |v, _| Some(v << 1 | more(1)? as usize))?;
                let far = (FAR_BASE.get(f)? + more(FAR_MORE[f])?) as usize;
                for _ in 0..len {
                    out.push(*out.get(out.len().checked_sub(far)?)?);
                }
            }
        }
        if out.len() > most {
            return None;
        }
    }
}

/// a picture that `png` wrote: wide, high, rows of red green blue. None: another PNG, or a damaged one
pub(crate) fn unpng(b: &[u8]) -> Option<(usize, usize, Vec<u8>)> {
    let four = |at: usize| b.get(at..at + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]) as usize);
    let (w, h, len) = (four(16)?, four(20)?, four(33)?);
    if b.get(1..4)? != b"PNG" || b.get(24..29)? != [8, 2, 0, 0, 0] || b.get(37..41)? != b"IDAT" || w == 0 || h == 0 || w > 4096 || h > 4096 {
        return None;
    }
    let stride = w * 3;
    let raw = inflate(b.get(41..41usize.checked_add(len)?)?, (stride + 1) * h)?;
    if raw.len() != (stride + 1) * h {
        return None;
    }
    let mut rgb: Vec<u8> = Vec::with_capacity(stride * h);
    for row in raw.chunks_exact(stride + 1) {
        if row[0] != 2 {
            return None;
        }
        for v in &row[1..] {
            let above = if rgb.len() < stride { 0 } else { rgb[rgb.len() - stride] };
            rgb.push(v.wrapping_add(above));
        }
    }
    Some((w, h, rgb))
}

/// a picture as the text an answer carries: PNG in base64
pub(crate) fn picture_text(w: usize, h: usize, rgb: &[u8]) -> String {
    base64(&png(w, h, rgb))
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
    pub(crate) fn ok(text: String) -> Reply {
        Reply { text, picture: None, failed: false }
    }

    pub(crate) fn no(text: String) -> Reply {
        Reply { text, picture: None, failed: true }
    }

    pub fn line(&self) -> String {
        format!("{{\"text\":{},\"failed\":{},\"picture\":{}}}", quote(&self.text), self.failed, self.picture.as_ref().map_or(String::from("null"), |p| quote(p)))
    }

    pub(crate) fn from_line(line: &str) -> Option<Reply> {
        let j = parse(line).ok()?;
        Some(Reply { text: j.text("text")?.to_string(), picture: j.text("picture").map(str::to_string), failed: j.get("failed") == Some(&J::Bool(true)) })
    }
}

pub const TOOLS: &str = r#"[
{"name":"cad_command","description":"Run CADaster commands, one per line, in order. Each line is one text command (the same the mouse sends). Stops at the first command that fails and says which and why; the commands before it stay done. Answers one line per command: the command, then what the program said (new names, volume in mm3, number of faces). Units: mm and degrees. Use cad_help for the commands.","inputSchema":{"type":"object","properties":{"commands":{"type":"string","description":"One command per line, for example: part name Plate\nrect from 0 0 to 60 40\nextrude height 10"}},"required":["commands"]}},
{"name":"cad_code","description":"Runs a program in Lua that builds the project: loops, functions, numbers that are calculated, parameters, questions whose answers the code goes on with. The better way for everything of more than a few commands; read cad_help with topic code first. All or nothing: after an error the project is as before, and the answer says the line. The result of the last run is replaced by the next one; work of another kind in the open project stays, the result is added to it as one step. Answers what the code printed and what it made; for parameters declared with choose { ... } or number { ..., min, max } also the values they take: give no others.","inputSchema":{"type":"object","properties":{"code":{"type":"string","description":"For example: params.w = 60\nsketch:new { on = \"xy\" }\nsketch:rect { from = {0, 0}, to = {params.w, 40} }\nlocal plate = body:extrude { height = 6, name = \"Plate\" }\nprint(measure:volume { row = plate })"},"params":{"type":"object","description":"Other values for the parameters of the code, for example {\"w\": 80}. A value that is not in the list or outside the limits of its parameter is refused with what it may be"},"add":{"type":"boolean","description":"true: add the result to the open project in any case"}},"required":["code"]}},
{"name":"cad_help","description":"The commands of CADaster with one example each; topic code: the language of cad_code on one page; a topic like body:extrude or body: that command or space with all names. Without a topic: the list of topics and the basic way of working. With a topic (sketch, extrude, fillet, chamfer, measure, tree, place, sheet, direct, holes, arrays, marks, window, files, standard, thread, bearings, profiles, pins): the commands of that topic.","inputSchema":{"type":"object","properties":{"topic":{"type":"string"}}}},
{"name":"cad_state","description":"The project as text: every row of the tree with its name and kind, for parts the volume, the number of faces and their history; which part is active, which rows are selected and which sketch is open.","inputSchema":{"type":"object","properties":{}}},
{"name":"cad_measure","description":"Measures; nothing is changed. Without of: exact numbers of parts from the geometry kernel: volume (mm3), number of faces, and the box the part fills in space (min and max corner, mm), of one part or of all. With of: the words after the command measure. of angle ...: angle edge 8 (between the two faces of an edge: through the material and from outside), angle face 1 top face 1 side 0 (two flat faces), angle edge 8 edge 5 or edge 8 face 3 (lines and planes), angle face 3 of a cone alone (half and full angle) or two round faces (their axes), angle line 0 line 1 (lines of the open sketch), angle point 0 0 0 point 10 0 0 point 10 5 0 (the middle one is the vertex). of distance edge 8 face 3: from the middle of an edge (the center of a circle) square to a flat face. of edgefaces: a sheet part, every edge face with its angle to the main surface, and those that are not exactly 90. Behind each thing the row in quotes when it is not the active part: face 3 \"Plate.2\". cad_help measure tells more.","inputSchema":{"type":"object","properties":{"part":{"type":"string","description":"The name of a part for volume, faces and box; leave out for all parts"},"of":{"type":"string","description":"What to measure instead, for example: angle edge 8, or: distance edge 8 face 3, or: edgefaces"}}}},
{"name":"cad_view","description":"A picture of the model as the program draws it (PNG). view: corner (from the front, right and above), front (straight at the plane of the open sketch) or current. Costs many tokens: use cad_state and cad_measure for checking numbers, the picture for checking shape.","inputSchema":{"type":"object","properties":{"view":{"type":"string","enum":["corner","front","current"]},"fit":{"type":"boolean","description":"show the whole active part (default true)"}}}},
{"name":"cad_undo","description":"Takes back the last command of the project (any kind: a sketch line, an extrude, a new part, a delete). Can be called several times.","inputSchema":{"type":"object","properties":{"times":{"type":"number"}}}},
{"name":"cad_save_step","description":"Writes a STEP file. With part: that part alone, in its own coordinates. Without: the whole project as one assembly file with every part at its place; negative bodies and cutting tools are left out and named (setting export.tools).","inputSchema":{"type":"object","properties":{"path":{"type":"string","description":"Where to write, a full path ending in .step"},"part":{"type":"string"},"anyway":{"type":"boolean","description":"Write it although a cut or a hole of a part in it could not be made (needed only when the setting export.failed_cut is refuse)"}},"required":["path"]}},
{"name":"cad_save_stl","description":"Writes a binary STL file for 3D printing. With part: that part alone, in its own coordinates. Without: the whole project, every part at its place, without negative bodies and cutting tools. Threaded standard parts (bolt, nut, countersunk, capscrew) are written with their real thread (thread angle per part: command fasteners.threadform).","inputSchema":{"type":"object","properties":{"path":{"type":"string","description":"Where to write, a full path ending in .stl"},"part":{"type":"string"},"anyway":{"type":"boolean","description":"Write it although a cut or a hole of a part in it could not be made (needed only when the setting export.failed_cut is refuse)"}},"required":["path"]}}
]"#;

pub const HELP: &str = "\
# basics
A project is a tree of rows. Every row has a NAME that is used once; in commands a name with spaces goes in double quotes. A name you give gets a number: part name Plate makes Plate.1, the next one Plate.2 (the answer says the name; set names.number on_clash: a number only when the name is taken; exact_name after the name: no number for this row). A name without its number (row Plate) means the only row of that name; several: refused with their list. A copy of Plate.1 is Plate.2, an instance of it Plate.1.1.
The three kinds of OBJECTS are assembly, part and sketch. They are independent: each is moved, hidden and deleted by itself, and nothing is hidden by the program. A new project is empty.
One sketch is OPEN: drawing commands go into it (none is open: drawing starts a new sketch on XY). A sketch IS its plane. Units: mm, degrees. Sketch coordinates are x y in the plane of the sketch.
One part is ACTIVE: the commands that change a part go to it. A PULL (extrude, make, revolve, helix, chamfer, sheet.plate, sheet.profile) turns the open sketch into a part or changes one: 1. a sketch made on a face of a part (sketch add|cut ...) changes THAT part; 2. else, when the active part is still empty (made with part), the body goes into it; 3. else a NEW part is made (a straight extrude: one for every separate outline). That part is the active one then. The sketch stays, shown; the part keeps a frozen copy: editing, moving or deleting the sketch later never changes the part.
Typical: part name Plate / rect from 0 0 to 60 40 / circle at 30 20 radius 5 / extrude height 10 / sketch cut on 1 face top / circle at 10 10 radius 3 / extrude height 4 cut
HOW A COMMAND IS WRITTEN: the first word is the operation, everything after it is NAME VALUE pairs in any order (name=value also works): extrude height 250 angle 5 is extrude angle 5 height 250. EVERY name is optional: what is left out takes the standard value for that case, and the answer says which (by default: ...). Only the points of a drawing have no default. Bare numbers (rect 0 0 10 10) are refused and the refusal shows the new form. Commands of an add-on carry its name: sheet.plate, fasteners.bolt; the bare name (sheet, fasteners, pins) lists them. Check with cad_state and cad_measure. A command that fails changes nothing and says why.
Topics for cad_help: sketch, extrude, fillet, chamfer, measure, tree, place, sheet, direct, holes, arrays, marks, window, files; of the libraries of standard parts: standard, thread, bearings, profiles, pins; vases: vase; gears: gears.

# sketch
rect from <x> <y> to <x> <y>           a rectangle (closed outline) by two opposite corners; or rect x <x> y <y> width <w> height <h>
poly points <x> <y> <x> <y> ...        a closed outline through these points
poly points <x> <y> ... arc <x> <y> around <x> <y> [left|right] points <x> <y> ...   the same with ARCS: arc goes on from the last point to the new one, around is its center (both ends equally far from it: write six decimals or more); left = counter-clockwise, right = clockwise, left out: the shorter way (half a circle needs the word); an arc back to the first point closes the outline. Example, a button with a rounded edge: poly points 0 0 5 0 5 4 arc 3 6 around 3 4 points 0 6 / revolve
ngon [at <x> <y>] [sides <n>] across <mm>|corners <mm>|side <mm> [turn <deg>]   a regular polygon (across the flats, the diameter through the corners, or the length of a side): ngon at 0 0 sides 6 across 30 turn 30 is a hexagon 30 across flats (at 0 0, sides 6, turn 0 when left out)
circle [at <x> <y>] radius <mm>      a circle (diameter <mm> instead of radius also works; at 0 0 when left out)
spline points <x> <y> ... [start_angle <deg>] [end_angle <deg>] [closed]   a smooth curve THROUGH the points; start_along line <n> / end_along line <n>: tangent to a line of the sketch
ellipse [at <x> <y>] radii <a> <b> [angle <deg>] [from_angle <deg> to_angle <deg>]   an ellipse, or an arc of it counter-clockwise
parabola vertex <x> <y> focus <x> <y> height <mm> [half right|left]   or parabola through <x> <y> <x> <y> <x> <y> angle 90 (three points, where its axis opens to)
conic from <x> <y> to <x> <y> apex <x> <y> rho 0.5   a conic arc; apex: where the end tangents meet
poly also takes these as SIDES, going on from the last point: spline <x> <y> ... smooth start|end|both; parabola <x> <y> apex <x> <y>; conic <x> <y> apex <x> <y> rho <r>; ellipse <x> <y> around <x> <y> radii <a> <b>. poly points 0 0 parabola 20 40 apex 10 0 points 0 40, then revolve = a true paraboloid
chain points <x> <y> <x> <y> ...      an OPEN chain of lines (the profile of a bent sheet); arcs in it as in poly: chain points 0 0 20 0 arc 20 10 around 20 5 left
An outline inside a larger one becomes a hole when extruded.
len line <n> length <mm>   dia circle <n> diameter <mm>   set the length of a line or the diameter of a circle (numbers from 0, in drawing order)
moveline line <n> by <dx> <dy>   movecircle circle <n> by <dx> <dy>   move an outline or a circle (dx <mm> and dy <mm> also work)
movepiece line <n> <n> circle <n> start <n> end <n> helper <n> by <dx> <dy> | from <x> <y> to <x> <y>   shift single pieces, or one end of a line, by a way or so that one point arrives at another; what moves keeps its size, lines that hang on it stretch, the rest stays
roundcorner line <a> <b> radius <mm>   rounds the corner where two straight lines of the open sketch meet: a true arc with a new number, the lines end where it touches them
mirrorpiece line <n> <n> circle <n> helper <n> about line <n>|helper <n> [about ...]   adds mirror images of these pieces; the originals stay, nothing ties an image to them; about once for each mirror line: all places of the mirrors; no image is made where the same piece is already
delete line <n> <n> circle <n>   single lines, arcs and circles go; the outline stays as open pieces   delete size line <n> circle <n>   only the set size goes
aux at <x> <y> dir <dx> <dy>          a helper line through a point in a direction (endless, not part of the body)\ndelete helper <n> ..                 takes helper lines away; the others keep their numbers\naux helper <n> turn <degrees> about <u> <v>   turns a helper line about a point; movepiece helper <n> by <u> <v> moves it\nline from <x> <y> to <x> <y>         one straight line (at an angle, or touching circles and arcs: below); rect, line, poly, ngon, circle, chain take the word aux at the end: the thing is AUXILIARY (short dashes, never part of an outline: no body, no hole)\naux line <n> [off] | aux lines <n>,<n>-<n> [off] | aux circle <n> [off] | aux circles ..   turns lines or circles auxiliary (off: real again); numbers never shift\naux mode on|off                     the next drawn things are auxiliary (not logged)
line from <x> <y> angle <deg> length <mm> | to <x> <y> | onto line|circle|helper <n>   one line from a point at an angle (counter-clockwise from x); its end: a length, the foot of a point on it, or exactly where it meets a piece (of several places near <x> <y> says which)
line touching circle|line <n> angle <deg> | parallel line|helper <n>  length <mm> near <x> <y> | to <x> <y> | onto ... <n>   a line that touches a circle or an arc (an arc is numbered with the lines) and begins there; near: a point beside the one of the two that is meant, on the side it runs to
line from <x> <y> touching circle|line <n> [near <x> <y>]   from a point to where it touches; line touching circle <n> circle <n> [near <x> <y> <x> <y>]   touches both, from the one to the other. The line is tied to nothing afterwards; the answer says where it touches
clear                                 empty the open sketch
edit sketch <n>                       choose step n of the history of the active part (from 1): with no sketch open (activate row <part>) a pull then changes the numbers of that step: extrude height 20
sketch xy|xz|yz [name <text>]          a new sketch at the origin (xy when left out; newsketch is the same as sketch xy); it is a row of the tree and the open one
sketch origin <x> <y> <z> [x_axis <x> <y> <z>] [y_axis <x> <y> <z>] [normal <x> <y> <z>] [name <text>]   a new sketch on a plane of its own; axes left out are worked out square to what is given (x: X of the world laid into the plane), axes that are not square are refused
sketch [add|cut] at <x> <y> <z> direction|towards <x> <y> <z> [name <text>]   a new sketch square to a direction through a point, or looking to a second point; the axes turn to the nearest axis of the project
sketch [add] on <n> [face top]         a new sketch on a face of the ACTIVE part: the top of what step n of its history made; what is pulled from it is added to that part
sketch cut on <n> [face top|floor|bottom]   the same, a pull cuts into that part: top (end of an added pull), floor (bottom of a cut), bottom (under the first body); sketch add|cut origin ... gives the plane in the coordinates of the part
The origin and axes of a sketch made with \"on\" are those of the outline of step n. activate row <sketch> opens a sketch again.

# extrude
extrude [height <mm>] [add|cut] [angle <deg>] [twist <deg>]   pull the open sketch straight (the default height of the settings when left out); for a sketch that lies on no face a height below 0 goes to the other side; add|cut change parts: with row \"A\" \"B\" through each of these rows, where it lies (an instance: its model gets the step at that place and every instance shows it); row left out: the selected rows, else the active one, else the part the sketch lies on; angle: a draft, the walls lean inward; twist: not on a face, the outline turns evenly while it is pulled (a helical gear), not together with angle
extrude cut through [...]   a cut right through the part, whatever it becomes: it has no height and is as deep as the part is each time it is made (a height that is as large as the part is now stays that height). With anywhere, shift, back, symmetric or each_side a height says which way it goes: extrude height -1 cut anywhere through
extrude ... lean_line <line> <deg> [<line> <deg> ...]   a lean of its own for single sides: extrude height 12 lean_line 0 45 3 -18. Pairs: the number of a line of the sketch (regions lists them), its degrees, + inwards like angle, - outwards; a line that is not named has the angle (0 when left out)
extrude [shift <mm>] height <mm> [back <mm> | symmetric | each_side] ...   shift: the pull begins so far off its sketch along the normal, the sketch stays where it is; back: a second height against the normal; symmetric: the height is the whole thickness, half to each side; each_side: the height is that of each side (height 14 symmetric is height 7 each_side). On a part such a height counts along the normal, as with anywhere\nextrude height <mm> add|cut anywhere [row \"<part>\" ...]   a pull whose sketch need not lie on a face: the height counts along the normal of the sketch (minus: against it); a cut with a height above 0 goes into the material: where only the side against the normal has any, it goes there. Holes through several parts: one sketch, select the parts or name them after row
extrude ... reach_line <line> <mm> [...]   the same said by how far that side has gone inwards at the full height (exact where degrees are not: a side that reaches the opposite one closes the body to a ridge); lean_circle, reach_circle: for circles. A side is gone where its neighbours meet; where all meet the body ends in a ridge or a point and the answer says at which height
WHAT a pull takes from the sketch (extrude, make, revolve, sheet.plate; the word regions alone lists the numbers): nothing said = every closed outline, inner ones are holes; or, also together:
  outline <n>          one outline WHOLE as it was drawn, whatever crosses it: extrude height 10 outline 1; outline 1 outline 2 = both as one body; make height 10 outline 1 outline 2 = a part of each
  run <line> <line> .. a closed way along lines that share end points, in their order (where there is one way only the lines between may be left out): extrude height 10 run 0 5
  regions <ids>        cells, as all lines cut the plane: regions 1,3 or regions at <x> <y>. On a face also rest = the face without the outlines drawn: extrude height 3 cut regions rest; with angle 60 it leaves a cone around a circle
  hole <n>             takes an outline away from outlines and runs; inner holes|ignore: is an outline inside a picked one a hole (yes when left out)



helix pitch <mm> turns <n>           a sketch that lies on no face: the closed outline of lines, to the right of the vertical line x = 0, goes round that line and climbs the pitch per turn (a thread ridge, a spring); pitch below 0: left hand; the outline must be lower than the pitch
loft through <sketch> <sketch> ... [smooth|ruled] [match corners|length]   ONE solid through the closed outlines of sketches on planes, in this order (a hull through its stations): the sections may have different numbers of sides, lines, arcs, splines. smooth: even walls through all; ruled: straight from each to the next
loft row <part> add|cut through <sketch> ...   the same, joined to a part or cut out of it, as a step. loft ... tie <x> <y> <x> <y>: these points belong together, one on each sketch
sweep profile <sketch> along <sketch> [seat drawn|zero] [keep square|upright] [round <mm>]   the closed outline of the first sketch carried along the lines, arcs and curves of the second one (open or closed). seat drawn: the profile was drawn on a plane square across the path; seat zero: the zero point of its sketch runs along the path, X to the right (of a closed path: outside), Y up. round: the corners between lines are made round (a bent pipe)
sweep [row <part> add|cut] profile <sketch> along edge <n> ... of <part>   along edges; or: along near <x> <y> <z> of <part>; along face near <x> <y> <z> [hole <k>] of <part> (the outline of a face, or of a hole in it: a frame round a window). A path that climbs and has sharp corners (a lip round a deck): keep upright
revolve cut|add [regions|outline|run ..]   the same solid cut out of the active part, or joined to it (a groove, a collar)
revolve [regions|outline|run ..]           a sketch that lies on no face: the closed outline (or the regions named) is turned a full turn around the vertical line x = 0 of the sketch: x is the radius, y the height. Lines give flat faces, cylinders, cones; an arc gives a torus, or a piece of a ball when its center lies on x = 0; a circle beside that line gives a ring. The outline may touch x = 0 only with one straight side
conecut [angle <deg>]                 a sketch on a face with ONE circle; everything outside the cone through that circle is cut away (30 degrees when left out: bolt heads, nuts, shaft ends). A chamfer on edges is another thing: topic chamfer

precision <mm> row <part> ...   THE PRECISION OF ZERO of a model (0.00001 when nothing is said; 0.000001 to 0.001): for cut, fuse and common two places nearer together than this are one place, what is farther apart stays apart. It is kept with the model and written into the file; precision new <mm>: of the models made from now on; precision between coarser|finer|part: which one counts where two models meet; precision alone: what every model has, and how many gaps were closed

# fillet
fillet radius <mm> edge <id> [<id> ...]   rounds edges of the ACTIVE part; it is a step of the part. Any edge between two faces that meet in a corner (line, arc, circle, ellipse, spline; outer or inner), its ends may run into round faces; not smooth edges, not edges of screw faces, not edges that meet in a corner without running on smoothly (first the upright edges, then the rim over them: that is one smooth chain)
fillet radius <mm> between <face> <face>   every edge between two faces; a face: <step> top | <step> bottom | <step> floor | <step> side <line> | <step> circle <circle> | face <id> (steps from 1, lines and circles of the sketch from 0): fillet radius 3 between 1 top 1 side 0. The name that lives longest when earlier steps change
fillet radius <mm> near <x> <y> <z>   the nearest edge to a point in the coordinates of the part
fillet ... [chain on|off] [tolerance <mm>]   chain on (when left out): an edge takes the edges along that it runs on into (the rim of a slot), the answer names them; off: only the edges named, a chain must then be named whole. tolerance: of free-form round faces (the setting model.fillet_tolerance when left out)
fillet change step <n> [radius <mm>] [edge ... | between ... | near ...]   other numbers for a fillet; fillet remove step <n> takes it away (the step keeps its place, change puts it back). Later steps are made again; when one does not fit any more the change is refused
edges [near <x> <y> <z>] [step <n>]   the edges of the active part: number, kind, length, the two faces, outer or inner or smooth (nothing to round), ends, the edges that go together with it (near: the 10 nearest; step: of the body before that step). Not logged. Edges made by other parts (cut, fuse, bolts) are not listed and take no fillet

delete face <id> [<id> ...]   deletes faces of the ACTIVE part, a step of the part, on any body (also from a STEP file): the faces round them grow until they close the gap (a hole, pocket, rib, pin, groove, fillet, chamfer). Only the named faces go: a blind hole is wall AND floor; the floor of a counterbore or pocket alone: its walls go on through
delete face near <x> <y> <z> [near ...]   the faces nearest to points of the part; delete face edge <id>   the fillet or chamfer that this edge borders. Refused with the reason when the gap cannot be closed; the part stays as it was
move face <id> [<id> ...] by <dx> <dy> <dz> [row \"<part>\"]   moves faces by a way in mm in the coordinates of the part, a step of the part, on any body (also from a STEP file): the faces round them grow or shrink until they meet again. A flat face: an offset along its normal; the wall of a hole or pin: it goes to another place; all faces of a pocket, rib or pin: the whole thing. Faces also by near <x> <y> <z> or edge <id>. A face that runs smoothly into another one (a fillet) needs that one too. Refused with the reason and the place; the part stays as it was

# chamfer
chamfer size <mm> edge <id> [<id> ...]   cuts edges of the ACTIVE part off flat, the same distance along both faces; a step of the part like a fillet. The edges it can take, their names (edge | between <face> <face> | near <x> <y> <z>), chain, tolerance and the list edges: as in the topic fillet
chamfer size <mm> size2 <mm> edge ...   two different distances; chamfer size <mm> angle <deg> edge ...   a distance along the first face, and the angle between that face and the chamfer. The FIRST face gets size: with between the face named first (chamfer size 3 size2 1 between 1 top 1 side 0: 3 on the top), else the one the row of edges names first; the answer says it; flip on: the faces change places
chamfer change step <n> [size <mm> [size2 <mm> | angle <deg>]] [flip on|off] [edge ... | between ... | near ...]   other numbers for a chamfer (size alone: equal again; what is not named stays); chamfer remove step <n> takes it away, change puts it back. The body under it stays what it was; later steps are made again
chamfer ...   on edges is refused, with a size that fits, where it is too large; at edges that meet in a corner (round the upright edges with fillet first, then chamfer the rim over them); at the border of a fillet (smooth: no corner there)

# measure
measure ...   every command that ONLY MEASURES starts with measure; a question: not logged, not undone, nothing changes. The view draws what was measured last (an angle until the model changes). Units of angles and digits: settings measure.angle_unit (deg, deg_min_sec, rad), measure.angle_digits. cad_measure takes the words after measure in of; without of it gives volume, faces and box
measure angle edge <id> [at <x> <y> <z>]      an edge between its two faces: through the material (a box 90, an inner corner 270) and from outside, outer or inner. A curved edge: at its middle or at the place nearest to the point (in space), and the smallest and largest along it when it varies
measure angle face <face> face <face>         two flat faces: through the material when they share an edge, else as seen from the line where their planes meet; and between their normals (they point out of the body). A face: its number, or as for fillet: 1 top, 1 side 0, 1 circle 0
measure angle face <id>                       a cone alone: half and full angle. Two round faces: between their axes. A round and a flat face: between axis and plane
measure angle edge <id> edge <id>             two straight edges, seen from where they meet (0 to 180), and with a sign as the view shows it; edge <id> face <id>: line and plane
measure angle line <n> line <n>               two lines of the open sketch (numbers from 0), with a sign about its normal
measure angle point <x> <y> <z> point <x> <y> <z> point <x> <y> <z>   at the second point (in space)
measure angle ... <id> \"<row>\"               another row than the active part (or the open sketch): measure angle face 3 \"A.1\" face 5 \"B.1\"; row \"<row>\" once for all. Parts are measured as they stand
measure edgefaces [row <row>] [thickness <mm>]   a sheet part: every face across the thickness with its angle to the main surface, the slanted ones first, with all digits; what is not 90 within sheet.square_tolerance_deg (1e-9) is marked. In the view square ones are lighter than the part, slanted ones red. thickness: for a body that was not made as a sheet
measure face <face> [\"<row>\"]             what a face is: what made it (fillet radius, chamfer size, hole, thread, pull, vase, gear; the numbers the step holds), then its kind and numbers (torus: main and minor radius). <face>: its number or 1 top, 1 side 0. A face of a body from STEP has no maker
measure edge <id> [\"<row>\"]               what an edge is: line (length), circle, arc (radius, angle), other (length)
about                                     the program, its fork, the days since its first start
measure off                             takes the drawing away
measure distance edge <id> [\"<row>\"] face <face> [\"<row>\"]   from the middle of an edge (the center of a circle) square to a flat face, in mm; the tool Measure sends the same line
measure distance <thing> <thing> [nearest]   the smallest distance; a thing: point <x> <y> <z>, edge <id> [\"<row>\"], face <face> [\"<row>\"], row \"<part or mesh>\" (one edge and one face need nearest)
measure box [row <row>] [all]              the exact box: from, to, size, middle; row: a part, or an assembly or an array: everything in it (measure volume row <row> the same: the sum)
measure compare row <a> with <b> [within <mm>]   how far two parts, or a part and a mesh, lie off each other, both ways, and where
The numbers of edges and faces are those of the body as it is shown (the word edges lists the same ones as long as no other part cuts or drills it).

# tree
part [name <text>]                    a new EMPTY part, the active one: the next body pulled from a sketch goes into it (a pull makes a part by itself, too)
assembly [name <text>]                a new assembly; new parts go into it
activate row <row>                    a part: make it ACTIVE (and close the open sketch); a sketch: OPEN it; an assembly: new parts go into it; activate root: new parts go to the top level. Not the same as select\nselect row <row> [<row> ...] | select off   SELECT rows, like a click in the tree (several = Shift+click); the commands on existing rows act on them when no row is named. Not a step of the model: not logged, not undone
rename [row <row>] to <new name>   (gets a number too: Base makes Base.1)      delete [row <row>]      hide [row <row>]      show [row <row>]   (row left out: the SELECTED rows, all of them; nothing selected: refused; the active part is never the default here; rename needs exactly one row)
move [row <row>] to <assembly>|root   put a row into an assembly or to the top level; move row <sketch> to <part> works too: a part and an assembly show their sketches in a folder \"Sketches\". Whatever is moved stays where it is in space, also into a turned or shifted assembly, and moves with what holds it from then on
eye sketches on|off [row <row>]       show or hide that whole folder (hide and show: one sketch)
copy [row <row>] [sketches]           a part (or sketch) of its own; it takes the next free number: Leg.1 gives Leg.2; with the word sketches the sketches in the part's folder are copied too. A copy of a standard part (bolt, pin ...) is an ordinary part that can be changed (the line then ends in own_part)
copy [row <assembly>] [parts instances|copies] [own \"<row>\" ...] [sketches]   a new assembly with the same tree: its parts are instances of the same parts (when left out) or own copies; own: these rows in it are own copies, the others instances (an assembly there: everything in it)
own [row <row>] [sketches] [name <text>]   an instance becomes a part of its own: its model with the whole history, in the same place, no tie to the others any more; its material, strength, coating and article as they were; it gets the next free number (Plate.1.1 gives Plate.2); an assembly: every instance in it
instance [row <row>]                  the same part once more (it follows every change of the part); the second number: Leg.1 gives Leg.1.1, Leg.1.2; not of an assembly: copy row <assembly> parts instances
mirror join|replace|part [row <row>] about plane xy|xz|yz [at <d>]|face near <x> <y> <z> [at <d>]|through <x> <y> <z> normal <x> <y> <z> [keep <x> <y> <z>]   join: the part and its mirror image become one body, one step of its history; replace: what lies beyond the plane goes first (keep: a point on the side that stays); part: the image is a row of its own
mirror plane xy|xz|yz [row <row>]     the part becomes its mirror image in that plane of the world; mirror off [row <row>] takes it back; mirror plane xz row <row> copy: the row stays and its mirror image stands beside it as a copy of its own (a part, an instance or an assembly)
lay plane xy|xz|yz [row <row>]        puts a sketch (or a part) onto that plane of the world      up axis y|z   which axis points up
list                                  the tree as text
section [row <sketch>] on|off|flip    the picture shows the bodies cut open by the plane of a sketch (the open one when left out); flip: the other half. Not logged, not undone. Sketches are hidden by bodies in the picture: this, or set sketch.through on, shows those inside. set section.side towards_viewer|normal|against: the half a new section takes away
Active and selected are two different things: the ACTIVE part is the one that commands on a part change (fasteners.thread, hole, fillet, sheet.flange, edit ...; drawing and pulls take the OPEN sketch); the SELECTED rows are what the commands on existing rows (hide, show, rename, delete, copy, instance, move, cut, fuse, common, combine, mirror, lay, material, color, fasteners.standard, fasteners.threadform, fix, join, place, turn, sheet.flat, sheet.box, step, stl) act on when no row is named. With nothing selected they refuse.

# place
place [row <row> ...] [dx <mm>] [dy <mm>] [dz <mm>]   move rows by a step in space (the selected rows when row is left out; at least one of dx, dy, dz)
turn [row <row> ...] [axis x|y|z] angle <deg> [center <x> <y> <z>]   turn rows around an axis of space through the center (axis z, center 0 0 0, the selected rows when left out)
A new copy or instance lies exactly on the original until it is placed.

# sheet
sheet.plate [thickness <mm>] [radius <mm>] [k <0..1>] [flip]   a sketch that lies on no face: a CLOSED outline becomes a flat sheet. Thickness, radius and k are those of the Sheet button when left out; with only thickness the radius and k of the sheet table for that thickness. k: where the fibre that keeps its length lies, from the inside, as part of the thickness (0.33 is usual for radius = thickness)\nsheet.profile [thickness <mm>] [radius <mm>] [k <0..1>] [length <mm>] [flip]   a sketch that lies on no face: an OPEN chain of lines becomes the profile of a bent sheet pulled to the length: every corner is a bend with the inside radius; the drawn lines are one surface, the material lies on their left (flip: right)\nA bare sheet does nothing: it lists the operations of the sheet add-on.
sheet.box [part <block>] base <face> [open <face> ...] [thickness <mm> radius <mm> k <k>] [lid <face>|split|none] [gap <mm>] [propose]   a sheet-metal box of the outer size of a block (a rectangular body parallel to the axes; the block stays as it is and is shown): the base face becomes the plate, closed faces next to it walls bent up 90 degrees, a closed face opposite the base a lid (a rim bent inward on the longest wall). A face is +x -x +y -y +z -z. The answer lists walls, lid, bends, seams. propose: only the proposal in words, nothing changes\nsheet.clashes [distance <mm>]   on a flat sheet with flanges: every pair of plates, walls, rims and bends nearer than the distance (0.5 when left out), nearest first\nsheet.flat [row <row>] [gap <mm>]       the flat pattern of a bent sheet, a tray or a flanged plate as a new part beside it
sheet.unfold_view [on|off] [row <row>]   shows a sheet part (the active one when no row is named) flat or folded: only the picture, no step of the model; export and measures use the folded body
sheet.tray width <mm> depth <mm> [thickness <mm> radius <mm> k <k>] [bend <angle> <length> ...]   a box folded from one sheet: the floor rectangle, then the same bends on all four sides: up by the angle (90 = upright, less = leaning outward), a straight piece of that length; every further bend pair bends the rim back outward (bend 90 50 when left out). The walls meet at the corners. Example: sheet.tray width 200 depth 120 thickness 4 radius 10 k 0.4 bend 90 50. First body of a part only. sheet.flat row \"<tray>\" gap <mm> makes its flat blank as a new part: gap is the distance between neighbouring walls at the corners when folded

# direct
Rows are named name.n1.n2: the name and the numbers are kept apart, the program gives the numbers (Part.1, Part.2; a copy of Part.1 is the next free one, Part.3; an instance of Part.1 is Part.1.1); use the label in quotes: \"Part.2\". Sketches stand first in the tree; a sketch never becomes a body.
make [height <mm>] [angle <deg>] [outline <n> ..] [sketches \"<sketch>\" ...]   DIRECT modeling: every separate outline of the open sketch (or of the sketches named) becomes a part of its own, pulled to the height (default height of the settings; below 0: the other side); holes inside an outline stay holes. The sketch stays and is free of the parts
cut [row <part>] by <tool>           the tool part is cut out of the part where it stands; fuse [row <part>] with <tool> joins it on; common [row <part>] with <tool> keeps what both hold. The tool stays a part and is hidden (show row <tool> shows it; after set model.keep_tool on it stays shown): move it and the part follows. combine [row <part>] takes all of it back. The tool may be an array or an assembly: every body in it, with all its repeats, in one step; one that cannot be joined refuses the line and is named
material name <name> [row <row>] | material off   the material of the part (the selected rows when row is left out; a name of library/materials.lua): color and mass
color hex #rrggbb [row <row>] | color off   a color of its own for the part (wins over the material; standard parts have the color of the setting colors.standard_part)
parts [all|shown]   the parts list: per part its count, name, norm, strength, material, coating, mass, article number (or: not entered), its model and its key; nothing is changed. A PART is a body with these words, an INSTANCE a row of the tree; equal rows are one part
part set [row <rows>] [all] material|density|strength|coating|article|color <value or off> ...   other words for the part of these rows. When the part stands elsewhere too, they get a part of their own on the same model; all, or part <n> in place of row: every instance
replace [row <rows>] [except <rows>] with part <n> | row <name> | fasteners.bolt size M10 length 40 ...   another part in their place (replace part <n> ...: every instance); they stay where they are, another size makes the holes anew

# holes
What cuts holes into other parts: a hidden negative body. Bolts, screws and dowels of the libraries of standard parts carry one; hole gives one to any part.
hole diameter <mm> [from <mm>] to <mm> [countersink_diameter <mm> countersink_angle <deg> | counterbore_diameter <mm> counterbore_depth <mm>]   gives the ACTIVE part a negative body of its own: a hole around its axis (the normal of the outline of its first step through its origin), from..to mm along it (from 0 when left out), with a countersink or a counterbore at its start; hole off removes it
detail [holes on|off] [sinks on|off] [chamfer <mm>]   switches of the program (not steps of the project): whether negative bodies cut holes, whether with countersinks and counterbores, and a chamfer on the hole edges

# arrays
An ARRAY is one row that repeats another row (a part, an assembly, an array): it holds the first one and its members, which are instances and follow it. Count and steps can be changed later; the names of the members that stay do not change. When what is repeated cuts a part, every member cuts.
array [row <row>] line [dx <mm>] [dy <mm>] [dz <mm>] count <n>   the step from one to the next (count: the first one counted); line to <x> <y> <z> count <n>: spread, the last one this far from the first; a grid: ... count <n> line2 dy <mm> count2 <m>
array [row <row>] around [axis x|y|z] [at <x> <y> <z>] count <n> [angle <deg> | step <deg>]   a full circle when neither is said; array [row <row>] helix [axis z] [at ..] count <n> step <deg> rise <mm>
array [row <row>] along edge <id> [of <part>] count <n> [from <0..1>] [to <0..1>] [orient normal|keep] [face 1 top]   along an edge (the word edges lists them; smooth runs are one curve), each with its Z out of the face beside it; also up the spiral edges of a twisted pull. place of the first one moves all, each in its own direction
array [row <row>] along wall [of <turned part>] [piece <n>] count <n> [from <0..1>] [to <0..1>] [orient normal|keep]   up the wall of a body made by revolve, no edge needed: its Z out of the wall, its X up the line. piece: a line of the sketch it was turned from; needed only where the outline has corners (the refusal lists the lines)
array [row <array>] count 12 | step 20 | dx 5 ...   other numbers; skip 3 5 | skip off: members switched off; apart: ordinary copies
cut row <part> by <tool> apply   an APPLIED cut: a step of the part that keeps the body of the tool; the tool is free after it (hidden; drop_tools deletes it): move, change or delete it, the part stays. Without apply a cut is LIVE: the part follows the tool, and delete of the tool is refused (apply row <part> first, or combine row <part>, which takes the live steps back). fuse and common: with instead of by. The part that was changed is the active one afterwards
cut row <part> by <tool> at <x> <y> <z> [normal <x> <y> <z>] [turn <deg>] at ... apply   one tool at many places, ONE step: where its origin goes, where its Z goes, its turn about Z. Or: at members of <array>, at points of <sketch>
apply row <part> [tools <tool> ...] [drop_tools]   the live cuts, fuses, commons and negative bodies of the part become steps of it
prove [row <part> ...]   the whole proof of these bodies (all when left out), now: every face and edge measured, closed meshes, the volume; says what is not sound and where. Nothing is changed
negative [row <tool> ...] [of <part>]   the tool (a part, an array, an assembly) takes material away from the part (the active one when left out) and stays a row: move, change, repeat it and the part follows; the same as cut row <part> by <tool>, said from the tool. negative row <tool> off ends it
negative hole diameter <mm> depth <mm>|through [mouth fillet|chamfer <mm> | countersink_diameter <mm> countersink_angle <deg> | counterbore_diameter <mm> counterbore_depth <mm>] [bottom flat | bottom cone <deg>] at <x> <y> <z> [normal <x> <y> <z>] [name <name>] [of <part>]   makes such a body: a hole, right through or with a depth, (through stays through: whatever makes the part thicker later, an earlier step, a moved face, more material, the hole goes on through it) its mouth plain, rounded, chamfered, countersunk or counterbored; at: the middle of its mouth, normal: the way out (0 0 1). array row \"Hole D6.1\" around count 8 gives eight
negative change row \"Hole D6.1\" diameter 7 [depth <mm>|through] [mouth fillet|chamfer <mm> | mouth plain | countersink_.. | counterbore_..] [bottom ..] [at <x> <y> <z>] [normal <x> <y> <z>]   other numbers for a hole that is there: what is not named stays, the row stays where it is, a name made of the diameter follows it (Hole D7.1). delete row \"Hole D6.1\" takes the hole away: the part is whole again there
negative hole diameter <mm> [depth <mm>|through] at <x> <y> <z> direction|towards <x> <y> <z> [of <part>]   the same by the way it goes; with towards and no depth: as deep as it is to that point
A member that would cut nothing, or whose cut the kernel cannot make (twisted and free-form walls), refuses the whole line. delete of the array: the first one stays; delete of the first one is refused (delete row <row> apart takes the array apart).

# marks
mark name <name> at <x> <y>          a named point in the open sketch (mark name <name> off removes it). Marks say where bolts go
fix [row <row>] on <part> mark <mark> [flip]   the row (a bolt) is put with its origin on the mark and its Z along the normal of that sketch (flip: the other way); it follows the part from then on. fix [row <row>] off frees it
join [row <part>] mark <mark> to <other> to_mark <mark>   the part is moved (not turned) so that its mark lies on the axis through the mark of the other part, and follows that part; along the axis it keeps its place. A second join of the same part is only checked. join [row <part>] off
Typical: a mark 15 mm from the left edge in the sketch of one plate, a mark 15 mm from the right edge in the other, join them, fix the bolt on one mark: move either plate and the bolt and both holes stay right.

# window
The window of the person, for a model that is connected to it; nobody has to sit at the computer. Every tool answers at once in every state; what cannot be done now says so and why.
cad_window   a picture of the whole window (ribbon, tree, panels, status line, the cursor of a show) and its numbers; region [x, y, width, height] and scale for a part of it
cad_show do start file <lesson.cdc>   plays a show; do status: playing, paused, STOPPED at step N line L with the message, or finished, and the last 10 steps; do wait seconds 50; do pause, go; do stop: Esc, back to the project of the person
cad_key key escape   one key as a person presses it: enter, tab, space, f4, a, ctrl+s
cad_log lines 40 run 0   the end of the log: this run (0) or one of the nine before; a show has a line there for every step
lesson start file \"<lesson.cdc>\" | lesson status | lesson stop | lesson pause | lesson go   the same as commands; runlog [lines <n>] [run <k>]   the end of a log

# files
picture file x.png [row A B] [size 1024] [view corner|front|back|left|right|top|bottom]   a picture of parts (white ground, grey): of the named rows (of an assembly or an array everything in it, instances too), else of the selected ones, else of all shown. Not of the window
picture atlas file x.png [rows A B] [columns 12] [names on|off] [scale one|each] [size 430] [view corner]   many parts in a grid, all at one scale, the name under each; size: the height of one cell
files.thumbnails on|off|state|check   Windows: the explorer shows the pictures of .cdg files (module cadaster_thumbs.dll beside the program)
save file <name>.cdf | <name>.cdg   the project as a file: .cdf = the formula (the commands), .cdg = the full file: formula, finished bodies and a picture, it opens without building. No ending: setting files.default_kind. A name without a folder goes into the folder projects beside the program. It writes over a file of that name without a question; the answer says so (replaced).
open file <name>   opens .cdf, .cdg, .cadaster or .txt (looked for in projects and examples when no folder is said); an empty project becomes that file; to a project that holds something its rows are ADDED (taken names get the next number, one undo takes the file away). open file <name> replace: it takes the place of the open project, which is kept as project-old.cadaster (nothing asks whether that was saved); set files.open_into replace does it always
step.open file \"<path>\" [as part|assembly] [name <row name>]   opens a STEP file: one solid becomes a part, several an assembly with the tree of the file (a solid used twice is one part and its instance). The file is copied into the folder imports beside the program and the project uses that copy. A file with something the kernel cannot hold exactly is refused whole, and the answer counts what (TOROIDAL_SURFACE: 12 faces ...). A read part can be hidden, moved, turned, copied, mirrored, coloured, measured, cut, saved; its history is one line STEP: <file>, <n> faces. Its flat faces take sketches; what the kernel refuses changes nothing
stl.open file \"<path>\" [name <row name>] [scale <factor>]   shows an STL file as a reference to model over: a row that is no part (never cut, exported, repeated); only its path is kept in the project
mesh.section [row <mesh>] [fit arcs|lines|spline] [within <mm>] [least <mm>] [near <x> <y>] [aux]   where the plane of the open sketch cuts the mesh, drawn into the sketch as closed outlines
mesh.recognise [row <mesh>] | file \"<path>\" [scale <factor>] [kinds flat] [angle <deg>] [within <mm>] [shell <n>|all] [name <text>]   a CLOSED mesh becomes a part: every flat region is one flat face with its holes (a round wall stays facetted), then faces, cuts, fillets, STEP work. The body is kept in the line: the STL file is not needed again. A mesh with holes, crossings, sides of more than two triangles is refused with the place
mesh.surfaces [row <mesh>] | file \"<path>\" [scale <factor>] [within <mm>] [bend <deg>]   which exact surfaces the triangles lie on: patches of plane, cylinder, cone, sphere, torus, free, with radii, axes, areas; the tolerance is measured from the mesh; the window shows the kinds in colours (mesh.surfaces off ends it). Nothing is made
mesh.holes [row <mesh>] | file \"<path>\"   what keeps a mesh from that, one line for each: holes (sides, size, a point), crowded sides, crossings
offset distance <mm> [side around|out|in|left|right] [corners round|sharp] [line <n>] [source keep|aux]   in the open sketch: the outline of lines and arcs as strokes (around: twice as wide, round ends), or the line beside an outline
shell [row <part>] thickness <mm> [open near <x> <y> <z>] [open face <n>] [side in|out]   the part becomes hollow; open: faces without a wall (repeat open)
text \"<text>\" [at <x> <y>] [height <mm>] [stroke <mm>] [spacing <mm>] [align left|center|right] [angle <deg>] [form outline|lines]   a text into the open sketch (Latin and Cyrillic letters, digits, signs) as outlines of lines and arcs; then extrude height 1 add|cut [angle 20]; \\n begins a new line
cylinder from <x> <y> <z> to <x> <y> <z> diameter <mm> [inner <mm>] [name <text>]   a rod or a tube from point to point, a new part
The project is kept in project.cadaster in the folder work beside the program after every command (the list of commands that made it).
In a script (cadaster --run) the files are written by step file <f> [row <row>] (one row: the named or the selected one), stepall file <f> (every shown row with a body, without negative bodies and cutting tools: set export.tools on writes them too; a path with blanks in quotes), stl file <f> [row <row>], stlall file <f>.
cad_save_step writes STEP files, cad_save_stl STL files (threaded standard parts with their real thread). undo takes back the last command. refused lists the lines of the project file that were refused when it was opened (kept in the file, not run).
";
fn help(app: &App, topic: &str) -> String {
    let topic = topic.trim().to_lowercase();
    let wanted = if topic.is_empty() { String::from("basics") } else { topic };
    // a topic of an add-on that is off is not explained
    let has = |a: &crate::addons::Addon| a.topics.contains(&wanted.as_str()) || a.help.lines().any(|l| l.strip_prefix("# ") == Some(wanted.as_str()));
    if let Some(a) = crate::addons::ADDONS.iter().find(|a| has(a) && !crate::addons::is_on(app, a.name)) {
        return crate::addons::off_line(a.name);
    }
    let mut out = String::new();
    let mut on = false;
    for line in HELP.lines().chain(crate::addons::ADDONS.iter().flat_map(|a| a.help.lines())) {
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
        return format!("no such topic: {wanted}. Topics: basics, sketch, extrude, fillet, chamfer, measure, tree, place, sheet, direct, holes, arrays, marks, files, standard, thread, bearings, profiles, pins, vase, gears");
    }
    out
}
pub(crate) fn state(app: &App) -> String {
    let sel = app.selected_labels();
    let sel = if sel.is_empty() { String::from("nothing") } else { sel.iter().map(|l| format!("\"{l}\"")).collect::<Vec<_>>().join(", ") };
    let p = &app.project;
    let part = if p.has_part() { p.name_of(p.part) } else { String::from("none") };
    let sketch = if p.sketch_open() { p.name_of(p.open) } else { String::from("none (drawing starts one on XY)") };
    let list = if p.nodes.is_empty() { String::from("the project is empty") } else { p.list() };
    let refused = match p.refused_lines().len() {
        0 => String::new(),
        n => format!("\n{n} lines of the project file were refused when it was opened and are not run (the command refused lists them)"),
    };
    let hands = &p.hands;
    let params = if hands.params.all.is_empty() { String::new() } else { format!("\nparameters (param:set {{ name = value }} changes one and builds anew):\n{}", hands.params.said()) };
    let bound = if hands.bound.is_empty() { String::new() } else { format!("\nhandles: {}", p.handles_said()) };
    format!("{list}\nactive part: {part}; selected: {sel}; open sketch: {sketch}{params}{bound}{refused}")
}
fn measure(app: &App, only: Option<&str>) -> Reply {
    let mut out = vec![];
    let only = match only.map(|o| app.project.find(o)) {
        Some(Err(e)) => return Reply::no(e),
        found => found.and_then(Result::ok),
    };
    for (i, n) in app.project.nodes.iter().enumerate() {
        if only.is_some_and(|o| o != i) {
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
            "\"{}\": {}, box from {:.3} {:.3} {:.3} to {:.3} {:.3} {:.3} (size {:.3} x {:.3} x {:.3})",
            n.name, p.about(), lo[0], lo[1], lo[2], hi[0], hi[1], hi[2], hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]
        ));
    }
    match (out.is_empty(), only) {
        (true, Some(o)) => Reply::no(format!("{} has no body. cad_state lists the names", app.project.name_of(o))),
        (true, None) => Reply::ok(String::from("no part has a body yet")),
        _ => Reply::ok(out.join("\n")),
    }
}
/// `cad_command` with commands space:verb { ... }: read whole first, then run up to the first that is refused
fn commands_new(app: &mut App, text: &str) -> Reply {
    let mut out = vec![];
    let done = app.run_commands(
        text,
        &mut |a, l| {
            a.saving.line = true;
            let (ok, said) = a.answered(|a| a.run(l));
            a.saving.line = false;
            a.note = said;
            ok
        },
        &mut |a, cmd| {
            out.push(format!("{cmd} -> {}", a.note.trim_start_matches("! ")));
            !a.note.starts_with('!')
        },
    );
    match (done, out.is_empty()) {
        (true, true) => Reply::no(String::from("no command given")),
        (true, false) => Reply::ok(out.join("\n")),
        _ => {
            out.push(String::from("STOPPED here: this command failed and changed nothing; the commands before it are done. cad_help with a space (sketch, body, row, vase) or a command (body:extrude) as its topic says how it is written."));
            Reply::no(out.join("\n"))
        }
    }
}

/// runs one tool on the program
pub fn call(app: &mut App, name: &str, args: &J) -> Reply {
    match name {
        "cad_code" => {
            let Some(text) = args.text("code") else { return Reply::no(String::from("cad_code needs code: a text in Lua")) };
            let mut given = vec![];
            if let Some(J::Obj(all)) = args.get("params") {
                for (k, v) in all.iter() {
                    let is = match v {
                        J::Num(n) => crate::luaml::Datum::Num(crate::code::plain(*n)),
                        J::Str(s) => crate::luaml::Datum::Str(s.clone()),
                        J::Bool(b) => crate::luaml::Datum::Bool(*b),
                        _ => return Reply::no(format!("cad_code: the parameter {k} is a number, a text, or true or false")),
                    };
                    given.push((k.clone(), crate::luaml::Node { at: Default::default(), is }));
                }
            }
            app.code_text(text, given, args.get("add") == Some(&J::Bool(true))).map_or_else(Reply::no, Reply::ok)
        }
        "cad_command" => {
            let Some(text) = args.text("commands") else { return Reply::no(String::from("cad_command needs commands: a text with one command per line")) };
            if crate::verbs_files::is_new(text) {
                return commands_new(app, text);
            }
            let mut out = vec![];
            for cmd in text.lines().flat_map(crate::pairs::commands_of).map(str::trim).filter(|c| !c.is_empty() && !c.starts_with('#')) {
                app.saving.line = true;
                    let (ok, said) = app.answered(|a| a.run(cmd));
                    app.saving.line = false;
                out.push(format!("{cmd} -> {}", said.trim_start_matches("! ")));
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
        // (a command or a space of the new form: from the table of the commands)
        "cad_help" if args.text("topic").is_some_and(|t| t.contains(':')) => {
            let topic = args.text("topic").unwrap_or("");
            crate::verbs::reference(topic).map_or_else(|| Reply::no(format!("there is no command {topic}. The spaces: {}", crate::verbs::spaces().join(", "))), Reply::ok)
        }
        "cad_help" if args.text("topic").is_some_and(|t| t.trim() == "code") => Reply::ok(String::from(crate::code::CARD)),
        "cad_help" => Reply::ok(help(app, args.text("topic").unwrap_or(""))),
        "cad_state" => Reply::ok(state(app)),
        "cad_measure" => match args.text("of") {
            None => measure(app, args.text("part")),
            Some(_) if args.text("part").is_some() => Reply::no(String::from("cad_measure takes part or of, not both; in of the row stands behind the thing: edge 8 \"Plate.2\"")),
            Some(of) => match app.run(&format!("measure {of}")) {
                true => Reply::ok(app.note.clone()),
                false => Reply::no(app.note.trim_start_matches("! ").to_string()),
            },
        },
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
            crate::addons::sheet::unfold_play::finish(app);
            match args.text("view").unwrap_or("current") {
                "corner" => app.key('h'),
                "front" => app.key('f'),
                _ => {}
            }
            // (the picture shows the whole active part, also while a sketch is the open one: `view fit` there would show the sketch)
            let mode = app.mode;
            if args.get("fit") != Some(&J::Bool(false)) {
                app.mode = crate::app::Mode::Model;
                app.key('x');
            }
            // a picture of a fixed, moderate size, whatever the window is
            let size = app.size;
            app.size = (960, 640);
            if args.get("fit") != Some(&J::Bool(false)) {
                app.key('x');
            }
            app.mode = mode;
            app.screen_now(&app.view, app.size);
            let c = app.frame();
            app.size = size;
            let mut px = vec![0u32; c.w * c.h];
            crate::soft::paint(&c, &mut px);
            let rgb: Vec<u8> = px.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect();
            Reply { text: format!("picture {} x {} pixels; {}", c.w, c.h, state(app)), picture: Some(base64(&png(c.w, c.h, &rgb))), failed: false }
        }
        "cad_save_step" => {
            let Some(path) = args.text("path") else { return Reply::no(String::from("cad_save_step needs path")) };
            let node = args.text("part").and_then(|n| app.project.find(n).ok());
            let warning = match app.export_gate(node, args.get("anyway") == Some(&J::Bool(true))) {
                Ok(w) => app.left_out(node).map_or(String::new(), |l| format!("; {l}")) + &w.map_or(String::new(), |w| format!("   ! {w}")),
                Err(e) => return Reply::no(e),
            };
            let text = match args.text("part") {
                Some(name) => match app.project.find(name).ok().and_then(|i| app.part_of(i)) {
                    Some(p) => Ok(p.step_text(name).into_owned()),
                    None => match node.filter(|&n| app.project.doc_at(n).is_none()) {
                        Some(n) => crate::stepasm::of_row(app, n),
                        None => Err(format!("there is no part with a body named {name}")),
                    },
                },
                None => crate::stepasm::write(&app.project, &app.lib, &app.set, None, "Project", &app.export_turn()),
            };
            let there = crate::export_said::there(path);
            match text.and_then(|t| crate::show::write(path, t).map_err(|e| e.to_string())) {
                Ok(()) => {
                    crate::recent::used(app, path.as_ref(), 0);
                    Reply::ok(format!("written: {path}{there}{warning}"))
                }
                Err(e) => Reply::no(e),
            }
        }
        "cad_save_stl" => {
            let Some(path) = args.text("path") else { return Reply::no(String::from("cad_save_stl needs path")) };
            let node = match args.text("part") {
                Some(name) => match app.project.find(name) {
                    Ok(i) => Some(i),
                    Err(e) => return Reply::no(e),
                },
                None => None,
            };
            match app.save_stl(node, Some(path), args.get("anyway") == Some(&J::Bool(true))) {
                true => Reply::ok(app.note.clone()),
                false => Reply::no(app.note.clone()),
            }
        }
        other => Reply::no(format!("there is no tool {other}")),
    }
}
// ---- the window listens, the --mcp process speaks MCP ----
/// the window side: takes tool calls on 127.0.0.1:port, one JSON line each, and hands them
/// to the window (wake tells it to look). Every connection has a thread of its own: one that waits for the
/// end of a show does not keep another from asking
pub fn listen(port: u16, to_window: std::sync::mpsc::Sender<Asked>, wake: impl Fn() + Send + Sync + 'static) -> Result<(), String> {
    let server = std::net::TcpListener::bind(("127.0.0.1", port)).map_err(|e| format!("mcp: port {port} is taken ({e})"))?;
    let patience = std::time::Duration::from_millis(gn!(time.mcp_look, u64));
    let wake = std::sync::Arc::new(wake);
    std::thread::spawn(move || {
        for mut stream in server.incoming().flatten() {
            let (to_window, wake) = (to_window.clone(), wake.clone());
            // (no thread to be had: this caller is not heard, the next one may be)
            let _ = std::thread::Builder::new().name(String::from("mcp")).spawn(move || {
                let Ok(heard) = stream.try_clone() else { return };
                let mut reader = std::io::BufReader::new(heard);
                let mut line = String::new();
                while reader.read_line(&mut line).is_ok_and(|n| n > 0) {
                    let Some(reply) = crate::mcp_window::hand_over(line.trim(), &to_window, &*wake, patience) else { return };
                    if stream.write_all(format!("{reply}\n").as_bytes()).is_err() {
                        break;
                    }
                    line.clear();
                }
            });
        }
    });
    Ok(())
}

/// the window answers one tool call line
#[cfg(test)]
pub fn answer(app: &mut App, line: &str) -> String {
    match parse(line) {
        Ok(j) => crate::mcp_window::answer(app, j.text("name").unwrap_or(""), j.get("arguments").unwrap_or(&J::Null)).line(),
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
// the working project as its file is now
pub(crate) fn on_disk(app: &App) -> Vec<u8> {
    app.home.as_ref().and_then(|h| std::fs::read(h).ok()).unwrap_or_default()
}
// the working project was written by another program since `seen` was read or written here: it is
// read again. What there is to say about it, when something is wrong with it
pub(crate) fn follow(app: &mut App, seen: &[u8]) -> Option<String> {
    let home = app.home.clone()?;
    if std::fs::read(&home).is_err() || on_disk(app) == *seen {
        return None;
    }
    app.open_home(home).then(|| app.note.trim_start_matches("! ").to_string())
}
/// all tools as one list on one line: those for the model, then those for the window (mcp_window.rs)
pub(crate) fn tools() -> String {
    format!("{},{}", TOOLS.trim_end().trim_end_matches(']').trim_end(), crate::mcp_window::TOOLS).replace('\n', "")
}

/// speaks MCP on stdin and stdout until stdin ends
/// (`trouble`: what went wrong when the working project was read; the first answer says it)
pub fn serve(app: &mut App, port: u16, trouble: Option<String>) {
    let mut trouble = trouble;
    let mut seen = on_disk(app);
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
                    quote("CADaster is a mechanical CAD. Call cad_help first: it explains the few text commands. Work in small steps with cad_command, check with cad_state and cad_measure, look with cad_view only when the shape matters. The window of the person: cad_window is a picture of all of it, cad_show plays a lesson and says where it is or why it stopped, cad_key presses a key, cad_log is the end of its log.")
                ))
            }
            "ping" => Ok(String::from("{}")),
            "tools/list" => Ok(format!("{{\"tools\":{}}}", tools())),
            "tools/call" => {
                let params = msg.get("params").cloned().unwrap_or(J::Null);
                let (name, args) = (params.text("name").unwrap_or("").to_string(), params.get("arguments").cloned().unwrap_or(J::Obj(vec![])));
                // the open window does the work when there is one
                let reply = ask_window(port, &name, &args).unwrap_or_else(|| {
                    // a window that was open since then has worked on: its project is taken, not
                    // the older one this process still holds
                    trouble = trouble.take().or(follow(app, &seen));
                    let mut reply = crate::mcp_window::answer_alone(app, &name, &args);
                    seen = on_disk(app);
                    if let Some(t) = trouble.take() {
                        reply.text = format!("CAREFUL: {t}\n{}", reply.text);
                    }
                    reply
                });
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
