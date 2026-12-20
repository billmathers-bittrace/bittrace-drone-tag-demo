use std::{env, path::{Path, PathBuf}};

fn main() {
    println!("cargo:rerun-if-env-changed=FORGE_GRAPH_C_DIR");
    println!("cargo:rerun-if-changed=bridge.c");
    let dir = env::var_os("FORGE_GRAPH_C_DIR").map(PathBuf::from)
        .expect("Set FORGE_GRAPH_C_DIR to your public lineup export's inference/c directory");
    assert!(dir.is_absolute(), "Use an absolute export directory");
    for name in ["graph.c", "graph.h"] {
        let file = dir.join(name);
        assert!(file.is_file(), "Missing {}", file.display());
        println!("cargo:rerun-if-changed={}", file.display());
    }
    cc::Build::new()
        .include(&dir)
        .file(dir.join("graph.c"))
        .file(Path::new("bridge.c"))
        .compile("lineup_export");
}
