use anyhow::{Ok, ensure};
use boiled::{corpus::text_files, index::one_book};
use clap::Parser;
use rayon::prelude::*;
use std::{collections::HashMap, path::Path, time::Instant};

/// Reads .txt files
#[derive(Parser)]
struct Args {
    /// Folder containing the .txt files to index
    path: String,
}

fn main() -> anyhow::Result<()> {
    // rayon::ThreadPoolBuilder::new()
    //     .num_threads(4)
    //     .build_global()?;
    let path = Args::parse();
    ensure!(
        Path::new(&path.path).is_dir(),
        "{} is not a folder (missing, or not a directory)",
        path.path
    );
    let result = text_files(&path.path);
    let mut empty_filled_later: HashMap<String, HashMap<usize, usize>> = HashMap::new();
    let mut skipped = 0;
    let mut count = 0;

    let parllel_time = Instant::now();
    let temp_vec: Vec<(usize, anyhow::Result<HashMap<String, usize>>)> = result
        .par_iter()
        .enumerate()
        .map(|(i, path)| (i, one_book(path)))
        .collect();

    println!("parllel_time : {:?}", parllel_time.elapsed());
    println!("totoal_document : {}", temp_vec.len());

    let merge_time = Instant::now();
    for item in temp_vec {
        let some_value = match item.1 {
            std::result::Result::Ok(value) => value,
            Err(e) => {
                eprintln!("{}", e);
                skipped += 1;
                continue;
            }
        };

        for (word, counting) in some_value {
            count += counting;
            empty_filled_later
                .entry(word)
                .or_default()
                .insert(item.0, counting);
        }
    }

    println!("totoal_words : {}", count);
    println!("unique_words : {}", empty_filled_later.len());
    println!("skipped : {}", skipped);
    println!("merging_time : {:?}", merge_time.elapsed());

    Ok(())
}
