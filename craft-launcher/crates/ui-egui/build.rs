fn main() {
    let file = "../../assets/brand/fortibyte-logo.svg";
    println!("cargo:rerun-if-changed={file}");
    println!("cargo:rustc-check-cfg=cfg(fortibyte_logo)");
    if std::path::Path::new(file).is_file() { println!("cargo:rustc-cfg=fortibyte_logo"); }
}
