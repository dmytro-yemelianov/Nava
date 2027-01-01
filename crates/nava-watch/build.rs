//! Puts the pictures of nava-view into the program: those of cargo's own checkout, so that
//! they are of the tag that the crate is.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

fn checkout() -> PathBuf {
    let cargo = std::env::var("CARGO").expect("cargo sets CARGO");
    let target = std::env::var("TARGET").expect("cargo sets TARGET");
    let out = Command::new(cargo)
        // not --offline: it names packages too that the build itself has not downloaded
        .args(["metadata", "--format-version", "1", "--locked"])
        .args(["--filter-platform", &target])
        .output()
        .expect("cargo metadata runs");
    let said = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success(), "cargo metadata: {said}");
    let all: serde_json::Value = serde_json::from_slice(&out.stdout).expect("cargo's JSON");
    let packages = all["packages"].as_array().expect("packages");
    let view = packages.iter().find(|p| p["name"] == "nava-view");
    let manifest = view.and_then(|p| p["manifest_path"].as_str());
    let manifest = Path::new(manifest.expect("nava-view is a dependency"));
    // <root>/crates/nava-view/Cargo.toml
    manifest.ancestors().nth(3).expect("its root").to_path_buf()
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../Cargo.lock");
    let root = checkout();
    let manifest = root.join("assets/manifest.toml");
    let text = std::fs::read_to_string(&manifest).expect("the manifest of the pictures");
    let named = |line: &str| {
        let file = line.strip_prefix("file = \"")?.strip_suffix('"')?;
        Some(file.to_string())
    };
    let files: BTreeSet<String> = text.lines().filter_map(named).collect();
    let mut code = String::new();
    let whole = |path: &Path| format!("{:?}", path.display().to_string());
    let looks = whole(&root.join("glyphs/looks.toml"));
    let _ = writeln!(
        code,
        "const MANIFEST: &str = include_str!({});",
        whole(&manifest)
    );
    let _ = writeln!(code, "const LOOKS: &str = include_str!({looks});");
    let _ = writeln!(code, "const FILES: &[(&str, &[u8])] = &[");
    for file in &files {
        let at = whole(&root.join(file));
        let _ = writeln!(code, "    ({file:?}, include_bytes!({at})),");
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("cargo sets OUT_DIR"));
    std::fs::write(out.join("art.rs"), code).expect("the list of the pictures");
}
