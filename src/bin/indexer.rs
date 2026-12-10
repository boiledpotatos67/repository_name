use anyhow::{Ok, ensure};
use boiled::corpus::text_files;
use boiled::index::build_index;
use boiled::storage::save_index;
use clap::Parser;
use std::path::Path;
use std::time::Instant;

/// Reads .txt files
#[derive(Parser)]
struct Args {
    /// Folder containing the .txt files to index
    path: String,
}

fn main() -> anyhow::Result<()> {
    let path = Args::parse();
    ensure!(
        Path::new(&path.path).is_dir(),
        "{} is not a folder (missing, or not a directory)",
        path.path
    );

    let duration = Instant::now();
    let paths = text_files(&path.path);
    let index = build_index(&paths);
    save_index(&index, "index.bin")?;

    println!("index.bin size : {}", std::fs::metadata("index.bin")?.len());
    println!("saved index in {:.2}", duration.elapsed().as_secs_f64());
    Ok(())
}
