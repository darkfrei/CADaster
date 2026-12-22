// the files of the built-in sets other than default (settings\ribbons\direct.lua) when the
// built-in layout changes with a new version. The rule:
//   - a file the person never changed is replaced by the new built-in layout without a word.
//     "Never changed" = its rows are exactly a built-in layout: the program writes a mark line
//     with a checksum of the rows under the comment at the top (since 0.0.45); a file without
//     the mark is compared with the checksums of the layouts that 0.0.43 and 0.0.44 wrote;
//   - a file the person changed is kept and read. When it was made from an older built-in
//     layout, one status line says that a newer one exists and how to get it:
//     `ribbon reset <set>` writes the built-in layout and keeps the old file as <set>.old.lua.
// The set default is not handled here: it keeps its own rule (a built-in function that no row
// calls is added to the file).
use crate::ribbon::{self, Entry, SetLook};

/// the start of the mark line
pub(crate) const MARK: &str = "-- built-in layout, untouched: ";

/// the checksums of the rows of the built-in direct.lua of older versions: 0.0.43, 0.0.43 after
/// 0.0.44 moved the Sheet Metal rows to the add-on's file, and 0.0.44 (the files are in
/// src/ribbon/old for the tests)
const OLD_DIRECT: [u64; 3] = [0x2364a11487dacd10, 0x317916028c9ebf3a, 0xeeb49a6c557501b6];

/// FNV-1a, 64 bits: a checksum, not a seal
pub(crate) fn fnv(text: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// the part of a set file after the comment at its top, without the mark line, line ends as
/// \n, trimmed
fn body(text: &str) -> String {
    let text = text.replace("\r\n", "\n");
    let lines: Vec<&str> = text.split('\n').collect();
    let from = lines.iter().position(|l| l.trim() == "]]").map_or(0, |i| i + 1);
    lines[from..].iter().filter(|l| !l.starts_with(MARK)).copied().collect::<Vec<_>>().join("\n").trim().to_string()
}

/// the checksum the mark line of a file names
fn mark_of(text: &str) -> Option<u64> {
    text.lines().find_map(|l| l.trim_end().strip_prefix(MARK)).and_then(|h| u64::from_str_radix(h.trim(), 16).ok())
}

/// the text of a built-in set's file: the rows and the mark line with their checksum
pub(crate) fn text(rows: &[Entry], look: &SetLook) -> String {
    marked(&ribbon::text_with(rows, look))
}

/// a built-in file with the mark line under the comment at its top
pub(crate) fn marked(t: &str) -> String {
    let sum = fnv(&body(t));
    match t.find("]]\n") {
        Some(at) => format!("{}]]\n{MARK}{sum:016x}\n{}", &t[..at], &t[at + 3..]),
        None => t.to_string(),
    }
}

/// what to do with the file of a built-in set
#[derive(Debug, PartialEq)]
pub(crate) enum Verdict {
    /// it is the built-in layout of now
    Same,
    /// a built-in layout of before that nobody changed: write the one of now over it
    Replace,
    /// changed by the person: keep it; `older`: it was made from an older built-in layout
    Kept { older: bool },
}

/// the verdict on the text of a file of a built-in set, beside the text of the built-in layout
/// of now
pub(crate) fn judge(file: &str, now: &str, set: &str) -> Verdict {
    let (sum, sum_now) = (fnv(&body(file)), fnv(&body(now)));
    if sum == sum_now {
        return Verdict::Same;
    }
    match mark_of(file) {
        Some(m) if m == sum => Verdict::Replace,
        Some(m) => Verdict::Kept { older: m != sum_now },
        None if set == "direct" && OLD_DIRECT.contains(&sum) => Verdict::Replace,
        None => Verdict::Kept { older: true },
    }
}

/// the status line for a kept file made from an older built-in layout
pub(crate) fn newer_note(set: &str) -> String {
    format!("kept as you changed it; a newer built-in layout of the set {set} exists: ribbon reset {set} writes it (your file is kept as {set}.old.lua)")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_old_built_in_files_are_known_and_replaced_and_a_changed_file_is_kept() {
        let (rows, look) = crate::ribbon_sets::builtin("direct").unwrap();
        let now = text(&rows, &look);
        assert_eq!(judge(&now, &now, "direct"), Verdict::Same);
        // a file with Windows line ends is the same file
        assert_eq!(judge(&now.replace('\n', "\r\n"), &now, "direct"), Verdict::Same);
        for old in [include_str!("ribbon/old/direct-043.lua"), include_str!("ribbon/old/direct-043-via-044.lua"), include_str!("ribbon/old/direct-044.lua")] {
            assert_eq!(judge(old, &now, "direct"), Verdict::Replace);
            // changed by hand: kept, and it was made from an older layout
            let changed = old.replacen("label = \"Pull\"", "label = \"Push\"", 1);
            assert_ne!(changed, old);
            assert_eq!(judge(&changed, &now, "direct"), Verdict::Kept { older: true });
            // the old checksums count for the set direct only
            assert_eq!(judge(old, &now, "mine"), Verdict::Kept { older: true });
        }
        // a file written by this version and changed by hand: kept, not older
        let changed = now.replacen("label = \"Pull\"", "label = \"Push\"", 1);
        assert_eq!(judge(&changed, &now, "direct"), Verdict::Kept { older: false });
        // an untouched file of this version is replaced by a later layout (new icons after a merge)
        let later_rows: Vec<Entry> = rows.iter().map(|e| Entry { icon: String::from("cube"), ..e.clone() }).collect();
        let later = text(&later_rows, &look);
        assert_eq!(judge(&now, &later, "direct"), Verdict::Replace);
        assert_eq!(judge(&changed, &later, "direct"), Verdict::Kept { older: true });
        // the mark line is written under the comment and read back
        assert!(now.contains(&format!("]]\n{MARK}")));
        assert_eq!(mark_of(&now), Some(fnv(&body(&now))));
        // the file reads back as the built-in rows
        let r = ribbon::read_with(&now, ribbon::registry(), &[], SetLook::default(), false, "direct.lua");
        assert!(r.skipped.is_empty(), "{:?}", r.skipped);
        assert_eq!((r.entries, r.look), (rows, look));
    }
}
