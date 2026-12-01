use anyhow::{Ok, ensure};
use boiled::{corpus::text_files, index::tokenize};
use clap::Parser;
use std::{collections::HashMap, path::Path, time::Instant};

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
    let mut skipped = 0;
    let mut count = 0;
    let result = text_files(&path.path);
    let total_documents = result.len();
    let mut empty_later_filled: HashMap<String, HashMap<usize, usize>> = HashMap::new();

    // for path in result {
    // let count = word_count(&path)?;
    // println!("{:?}, {}", path, count);
    // }

    let start = Instant::now();
    for (index, path) in result.iter().enumerate() {
        let file = match std::fs::read_to_string(path) {
            std::result::Result::Ok(file) => file,
            Err(e) => {
                eprintln!("Warning: skipping file {:?}, due to : {}", path, e);
                skipped += 1;
                continue;
            }
        };
        for word in tokenize(&file) {
            let some_value = empty_later_filled.entry(word).or_default();
            *some_value.entry(index).or_default() += 1;
            count += 1
        }
    }
    let duration = start.elapsed();

    println!("document : {}", total_documents);
    println!("total_words : {}", count);
    println!("unique_words : {}", empty_later_filled.len());
    println!("execution_time : {:?}", duration);
    println!("skipped : {}", skipped);
    Ok(())
}
