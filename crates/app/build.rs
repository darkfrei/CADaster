// the icon of cadaster.exe: on Windows the ready resource file art/cadaster.res is linked in.
// It is made from art/cadaster.ico with:  zig rc app.rc   (app.rc holds: 1 ICON "cadaster.ico")
fn main() {
    println!("cargo:rerun-if-changed=../../art/cadaster.res");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let res = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../art/cadaster.res");
        println!("cargo:rustc-link-arg-bins={}", res.display());
    }
}
