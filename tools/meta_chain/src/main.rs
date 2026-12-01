mod mesh;
mod recipes;
mod vram;

use rayon::join;
use std::env;
use std::path::PathBuf;
use std::time::Instant;

fn main() {
    let started = Instant::now();
    let repo_root: PathBuf = env::current_dir().unwrap_or_else(|error| {
        eprintln!("[Meta-Chain] Cannot determine current directory: {error}");
        std::process::exit(2);
    });

    // Each pre-flight stage runs concurrently on Rayon worker threads.
    let (vram_result, (recipe_result, mesh_result)) = join(
        || vram::run(&repo_root),
        || join(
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
