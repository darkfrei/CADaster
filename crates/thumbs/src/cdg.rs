// The picture out of a .cdg file, and nothing else of it. The container is that of crates/app/src/fullfile.rs, the PNG is
// the one crates/app/src/mcp.rs writes (8 bit RGB, one IDAT, the fixed code of deflate, every row as the difference to the
// row above). No Windows here: the tests of the program include this file and read what the program writes.
//
// The bytes come from a file of anybody: every length is checked, nothing here may panic.

/// rows of blue, green, red, alpha from the top, as a bitmap of Windows wants them
#[derive(Debug, PartialEq)]
pub struct Bitmap {
    pub width: usize,
    pub height: usize,
    pub bgra: Vec<u8>,
}

const MAGIC: [u8; 8] = [0x89, b'C', b'D', b'G', b'\r', b'\n', 0x1a, b'\n'];
const HEAD: usize = 24;
const ENTRY: usize = 48;
/// the longest beginning of a file that is read to find the picture
pub const MOST_READ: usize = 16 << 20;
const MOST_SIDE: usize = 1024;

fn number(b: &[u8]) -> u64 {
    b.iter().rev().fold(0, |n, x| n << 8 | *x as u64)
}

/// how many bytes of the file are needed, as far as these first bytes tell; Ok(n) with n <= b.len(): they are all there
pub fn needed(b: &[u8]) -> Result<usize, &'static str> {
    if b.len() < HEAD {
        return Ok(HEAD);
    }
    if b[..8] != MAGIC || number(&b[8..12]) != 1 {
        return Err("not a .cdg file");
    }
    let n = number(&b[12..16]) as usize;
    if n > 256 {
        return Err("damaged table");
    }
    let table = HEAD + n * ENTRY + 8;
    if b.len() < table {
        return Ok(table);
    }
    let (from, len) = picture_place(b, n)?;
    from.checked_add(len).filter(|end| *end <= MOST_READ).ok_or("the picture is too far in")
}

fn picture_place(b: &[u8], n: usize) -> Result<(usize, usize), &'static str> {
    let entries = b.get(HEAD..HEAD + n * ENTRY).ok_or("cut off")?;
    let e = entries.chunks_exact(ENTRY).find(|e| e[..8] == *b"preview\0" && e[8..16].iter().all(|c| *c == 0)).ok_or("the file holds no picture")?;
    let (from, len) = (number(&e[24..32]), number(&e[32..40]));
    Ok((usize::try_from(from).map_err(|_| "damaged table")?, usize::try_from(len).map_err(|_| "damaged table")?))
}

/// the picture of a file (its beginning is enough, see `needed`)
pub fn picture(b: &[u8]) -> Result<Bitmap, &'static str> {
    let end = needed(b)?;
    if b.len() < end || b.len() < HEAD {
        return Err("cut off");
    }
    let (from, len) = picture_place(b, number(&b[12..16]) as usize)?;
    let png = from.checked_add(len).and_then(|end| b.get(from..end)).ok_or("cut off")?;
    unpng(png).ok_or("the picture cannot be read")
}

fn unpng(b: &[u8]) -> Option<Bitmap> {
    let four = |at: usize| b.get(at..at + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]) as usize);
    let (w, h, len) = (four(16)?, four(20)?, four(33)?);
    if b.get(1..4)? != b"PNG" || b.get(24..29)? != [8, 2, 0, 0, 0] || b.get(37..41)? != b"IDAT" || w == 0 || h == 0 || w > MOST_SIDE || h > MOST_SIDE {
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
    let bgra = rgb.chunks_exact(3).flat_map(|p| [p[2], p[1], p[0], 255]).collect();
    Some(Bitmap { width: w, height: h, bgra })
}

const LEN_BASE: [u32; 29] = [3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258];
const LEN_MORE: [u32; 29] = [0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0];
const FAR_BASE: [u32; 30] = [1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577];
const FAR_MORE: [u32; 30] = [0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13];

// one block with the fixed code of deflate, behind the two bytes of zlib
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
        // 7 bits for 256..=279, 8 for 0..=143 and 280..=287, 9 for 144..=255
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

/// no side longer than `side`: every point the mean of those it stands for. A smaller picture stays as it is
pub fn shrunk(p: Bitmap, side: usize) -> Bitmap {
    let long = p.width.max(p.height);
    if side == 0 || long <= side {
        return p;
    }
    let (w, h) = ((p.width * side / long).max(1), (p.height * side / long).max(1));
    let mut bgra = Vec::with_capacity(w * h * 4);
    for y in 0..h {
        let (y0, y1) = (y * p.height / h, ((y + 1) * p.height / h).max(y * p.height / h + 1));
        for x in 0..w {
            let (x0, x1) = (x * p.width / w, ((x + 1) * p.width / w).max(x * p.width / w + 1));
            let n = ((x1 - x0) * (y1 - y0)) as u32;
            for c in 0..4 {
                let sum: u32 = (y0..y1).flat_map(|j| (x0..x1).map(move |i| (i, j))).map(|(i, j)| p.bgra[(j * p.width + i) * 4 + c] as u32).sum();
                bgra.push(((sum + n / 2) / n) as u8);
            }
        }
    }
    Bitmap { width: w, height: h, bgra }
}
