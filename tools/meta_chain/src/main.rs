mod mesh;
mod recipes;
mod snbt;
mod vram;

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let started = Instant::now();
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("tools/meta_chain must be two directories below repository root")
        .to_path_buf();

    // Four independent pre-flight stages execute concurrently on Rayon.
    let (vram_result, (recipe_result, (mesh_result, snbt_result))) = rayon::join(
        || vram::run(&repo_root),
        || rayon::join(
            || recipes::run(&repo_root),
            || rayon::join(
                || mesh::run(&repo_root),
                || snbt::run(&repo_root),
            ),
        ),
    );

    let mut failed = false;
    for (stage, result) in [
        ("VRAM Squasher", vram_result),
        ("Integer Recipe LUT + NBT Audit", recipe_result),
        ("Mesh Culler", mesh_result),
        ("SNBT Minifier", snbt_result),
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
