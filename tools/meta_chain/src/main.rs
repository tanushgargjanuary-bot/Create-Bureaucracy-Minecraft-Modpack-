mod mesh;
mod recipes;
mod vram;

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let started = Instant::now();
    // Cargo sets this to tools/meta_chain even when invoked from another
    // working directory, so generated paths always resolve from repo root.
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("tools/meta_chain must be two directories below repository root")
        .to_path_buf();

    // Three independent pre-flight stages execute concurrently on Rayon.
    let (vram_result, (recipe_result, mesh_result)) = rayon::join(
        || vram::run(&repo_root),
        || rayon::join(
            || recipes::run(&repo_root),
            || mesh::run(&repo_root),
        ),
    );

    let mut failed = false;
    for (stage, result) in [
        ("VRAM Squasher", vram_result),
        ("Recipe LUT Generator", recipe_result),
        ("Mesh Culler", mesh_result),
    ] {
        if let Err(error) = result {
            eprintln!("[Meta-Chain] {stage} failed: {error}");
            failed = true;
        }
    }

    println!("[Meta-Chain] Execution time: {} ms", started.elapsed().as_millis());
    if failed {
        std::process::exit(1);
    }
}
