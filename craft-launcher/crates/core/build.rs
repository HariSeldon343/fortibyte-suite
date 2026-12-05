use std::{env, fs, path::PathBuf};
fn main() -> std::io::Result<()> {
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or_else(|| std::io::Error::other("OUT_DIR"))?);
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or_else(|| std::io::Error::other("CARGO_MANIFEST_DIR"))?);
    println!("cargo:rerun-if-changed=assets/local-details.rs");
    let own = manifest.join("../../assets/app-icons-fortibyte");
    println!("cargo:rerun-if-changed={}", own.display());
    let icon = include_bytes!("../../assets/app-icon/artcraft-launcher-1024.png");
    fs::create_dir_all(out.join("app-icons"))?;
    let mut arms = String::new();
    for id in include_str!("assets/local-installers.txt").lines() {
        let file = own.join(format!("{id}.png"));
        if file.is_file() {
            fs::copy(&file, out.join("app-icons").join(format!("{id}.png")))?;
            arms.push_str(&format!("        {id:?} => Some(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets/app-icons-fortibyte/{id}.png\"))),\n"));
        } else {
            fs::write(out.join("app-icons").join(format!("{id}.png")), icon)?;
        }
    }
    let app_icons = format!("fn bundled_app_icon_png(id: &str) -> Option<&'static [u8]> {{\n    match id {{\n{arms}        _ => Some(include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../assets/app-icon/artcraft-launcher-1024.png\"))),\n    }}\n}}\n");
    for (name, bytes) in [
        ("catalog.rs", include_bytes!("assets/local-catalog.rs").as_slice()),
        ("details.rs", include_bytes!("assets/local-details.rs").as_slice()),
        ("app_icons.rs", app_icons.as_bytes()),
        ("catalog.toml", b""), ("catalog.toml.sig", b""),
        ("installer-apps.txt", include_bytes!("assets/local-installers.txt").as_slice()),
    ] { fs::write(out.join(name), bytes)?; }
    Ok(())
}
