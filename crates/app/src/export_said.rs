// what an export says of the file it wrote (0.0.91): its size and what is in it

/// "812 bytes", "41.3 KB", "7.2 MB"
pub(crate) fn bytes(n: u64) -> String {
    match n {
        0..=999 => format!("{n} bytes"),
        1000..=999_999 => format!("{:.1} KB", n as f64 / 1e3),
        _ => format!("{:.1} MB", n as f64 / 1e6),
    }
}

/// the answer to `step file` and `stepall file`: counted in the text that was written
pub(crate) fn step(file: &str, what: &str, text: &str) -> String {
    let count = |word: &str| text.matches(word).count();
    let many = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    format!("saved {file} ({}): STEP, {what}: {}, {}", bytes(text.len() as u64), many(count("MANIFOLD_SOLID_BREP(") + count("BREP_WITH_VOIDS("), "solid"), many(count("ADVANCED_FACE("), "face"))
}
