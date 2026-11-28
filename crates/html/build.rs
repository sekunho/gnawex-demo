use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo::rerun-if-env-changed=APP_ASSETS_DIST");

    let dist = env::var("APP_ASSETS_DIST")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../assets/dist")
        });
    let manifest = dist.join("manifest.txt");
    println!("cargo::rerun-if-changed={}", manifest.display());

    let mut out = String::from("macro_rules! static_asset {\n");
    for (name, hashed) in fs::read_to_string(&manifest)
        .expect("assets/dist/manifest.txt missing, run `just build-assets`")
        .lines()
        .filter_map(|line| line.split_once(' '))
    {
        out += &format!("    ({name:?}) => {{ \"/assets/dist/{hashed}\" }};\n");
    }
    out += "}\n";

    fs::write(
        PathBuf::from(env::var("OUT_DIR").unwrap()).join("assets.rs"),
        out,
    )
    .unwrap();
}
