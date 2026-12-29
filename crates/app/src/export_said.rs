// what an export says of the file it wrote (0.0.91): its size and what is in it

/// "812 bytes", "41.3 KB", "7.2 MB"
pub(crate) fn bytes(n: u64) -> String {
    match n {
        0..=999 => format!("{n} bytes"),
        1000..=999_999 => format!("{:.1} KB", n as f64 / 1e3),
        _ => format!("{:.1} MB", n as f64 / 1e6),
    }
}

/// what is added to an answer when the file was there before it was written
pub(crate) fn there(file: &str) -> &'static str {
    match std::path::Path::new(file).is_file() {
        true => crate::saving::REPLACED,
        false => "",
    }
}

/// the answer to `step file` and `stepall file`: counted in the text that was written
pub(crate) fn step(file: &str, what: &str, text: &str) -> String {
    let count = |word: &str| text.matches(word).count();
    let many = |n: usize, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    // an assembly: how many bodies stand in it, and how many of them are different ones. (Every row in it is used once; a row that is an
    // assembly itself is a product without a shape)
    let (uses, shapes) = (count("=NEXT_ASSEMBLY_USAGE_OCCURRENCE("), count("ADVANCED_BREP_SHAPE_REPRESENTATION("));
    let what_is_in = match uses {
        0 => many(count("MANIFOLD_SOLID_BREP(") + count("BREP_WITH_VOIDS("), "solid"),
        _ => format!("{} ({})", many(uses - (count("=PRODUCT(") - shapes - 1), "thing"), many(shapes, "different shape")),
    };
    format!("saved {file} ({}): STEP, {what}: {what_is_in}, {}", bytes(text.len() as u64), many(count("ADVANCED_FACE("), "face"))
}
