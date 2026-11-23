//! Embeds every translation file in lang/ (see src/i18n.rs). Languages without a file yet are
//! simply not offered.
use std::{env, fs, path::Path};

fn main() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("lang");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut out = String::from("pub const FILES: &[(&str, &str)] = &[\n");
    if let Ok(rd) = fs::read_dir(&dir) {
        let mut files: Vec<_> = rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "txt")).collect();
        files.sort();
        for p in files {
            let code = p.file_stem().unwrap().to_string_lossy().to_string();
            if code == "en" {
                continue;
            }
            println!("cargo:rerun-if-changed={}", p.display());
            out += &format!("    ({:?}, include_str!({:?})),\n", code, p.display().to_string());
        }
    }
    out += "];\n";
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("lang_files.rs"), out).unwrap();
}
