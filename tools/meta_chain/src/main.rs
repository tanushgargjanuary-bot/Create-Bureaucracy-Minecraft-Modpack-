mod mesh;
mod recipes;
mod release;
mod schematics;
mod snbt;
mod vram;

use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let started = Instant::now();
    let release_requested = std::env::args().any(|argument| argument == "--release");
    let repo_root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|path| path.parent())
        .expect("tools/meta_chain must be two directories below repository root")
        .to_path_buf();

    // Five independent offline pre-flight stages execute concurrently on Rayon.
    let (vram_result, (recipe_result, (mesh_result, (snbt_result, schematic_result)))) = rayon::join(
        || vram::run(&repo_root),
        || rayon::join(
            || recipes::run(&repo_root),
            || rayon::join(
                || mesh::run(&repo_root),
                || rayon::join(
                    || snbt::run(&repo_root),
                    || schematics::generate_all(&repo_root).map(|_| ()),
                ),
            ),
        ),
    );

    let mut failed = false;
    for (stage, result) in [
        ("VRAM Squasher", vram_result),
        ("Integer Recipe LUT + NBT Audit", recipe_result),
        ("Mesh Culler", mesh_result),
        ("SNBT Minifier", snbt_result),
        ("Procedural Structure NBT", schematic_result),
    ] {
        if let Err(error) = result {
            eprintln!("[Meta-Chain] {stage} failed: {error}");
            failed = true;
        }
    }

    println!("[Meta-Chain] Execution time: {} ms", started.elapsed().as_millis());
    if failed {
        eprintln!("[Meta-Chain] Release staging skipped because one or more pre-flight stages failed.");
        std::process::exit(1);
    }

    if release_requested {
        match release::run(&repo_root) {
            Ok(path) => println!("[Meta-Chain] Release packages ready at {}", path.display()),
            Err(error) => {
                eprintln!("[Meta-Chain] Release packaging failed: {error}");
                std::process::exit(1);
            }
        }
    }
}
